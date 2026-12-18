//! Account sessions use the hub credential vault. Refresh jobs are leased in PostgreSQL.
mod browser;
mod feeds;
mod hardcover;
mod reconcile;
mod worker;
use super::{
    graphql::{audit, on},
    model::{bad, id},
};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal},
    fleet::{
        access::operator_only,
        credentials::{self, Secret, Vault},
    },
    ids::SourceSecretId,
};
use async_graphql::{Context, InputObject, Result, SimpleObject};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
pub use worker::spawn;

#[derive(Serialize, Deserialize)]
enum Grant {
    Feed(String),
    Device {
        client: String,
        device: String,
        until: i64,
        interval: i64,
    },
    Session {
        client: String,
        access: String,
        refresh: String,
        until: i64,
    },
}
impl Grant {
    fn seal(&self) -> Result<Secret> {
        serde_json::to_vec(self).map(Secret::new).map_err(internal)
    }
}
#[derive(SimpleObject, sqlx::FromRow)]
#[graphql(name = "LibraryConnection")]
pub(super) struct Account {
    id: String,
    provider: String,
    label: String,
    state: String,
    checked: Option<String>,
    next_run: String,
}
#[derive(InputObject)]
#[graphql(name = "LibraryConnectionInput")]
pub(super) struct Input {
    action: String,
    id: Option<String>,
    provider: Option<String>,
    label: Option<String>,
    #[graphql(secret)]
    value: Option<String>,
}
#[derive(SimpleObject)]
#[graphql(name = "LibraryConnectionResult")]
pub(super) struct Connected {
    id: String,
    code: Option<String>,
}
#[derive(SimpleObject, Serialize, Deserialize)]
#[graphql(name = "LibraryIncoming")]
pub(super) struct ReadingEntry {
    external_id: String,
    title: String,
    author: String,
    isbn: Option<String>,
    status: Option<String>,
    rating: Option<f64>,
    finished: Option<String>,
    released: Option<i32>,
}

pub(super) async fn accounts(db: &PgPool) -> Result<Vec<Account>> {
    sqlx::query_as("select id::text,provider,label,case when secret_id is null then 'local-'||state else state end as state,checked::text,next_run::text from library.connection order by provider,label")
        .fetch_all(db).await.map_err(internal)
}
pub(super) async fn incoming(db: &PgPool, account: &str) -> Result<Vec<ReadingEntry>> {
    let rows = sqlx::query_scalar::<_, sqlx::types::Json<ReadingEntry>>(
        "select i.payload from library.incoming i left join library.source_record s
        on s.account_name='connected:'||i.account_id::text and s.external_id=i.external_id
        where i.account_id=$1 and s.copy_id is null order by i.external_id",
    )
    .bind(id(account)?)
    .fetch_all(db)
    .await
    .map_err(internal)?;
    Ok(rows.into_iter().map(|row| row.0).collect())
}
pub(super) async fn manage(ctx: &Context<'_>, input: Input) -> Result<Connected> {
    operator_only(ctx, "manageLibraryConnection")?;
    on(ctx).await?;
    if matches!(input.action.as_str(), "connect" | "browser") {
        return register(ctx, input).await;
    }
    let account = id(input.id.as_deref().ok_or_else(|| bad("id"))?)?;
    let mut tx = begin(ctx).await?;
    let (secret, provider): (Option<SourceSecretId>, String) =
        sqlx::query_as("select secret_id,provider from library.connection where id=$1 for update")
            .bind(account)
            .fetch_optional(&mut *tx)
            .await
            .map_err(internal)?
            .ok_or_else(|| bad("id"))?;
    match input.action.as_str() {
        "disconnect" => {
            sqlx::query("delete from library.connection where id=$1")
                .bind(account)
                .execute(&mut *tx)
                .await
                .map_err(internal)?;
            if let Some(secret) = secret {
                credentials::clear_source_secret(&mut tx, (secret, account.into()))
                    .await
                    .map_err(internal)?;
            }
        }
        "refresh" => {
            sqlx::query("update library.connection set next_run=now(),state='queued' where id=$1 and state in ('ready','retry')")
                .bind(account).execute(&mut *tx).await.map_err(internal)?;
        }
        _ if secret.is_none() => browser::update(&mut tx, account, &provider, &input).await?,
        _ => return Err(bad("action")),
    }
    audit(
        ctx,
        &mut tx,
        serde_json::json!({"account":account,"operation":input.action}),
    )
    .await?;
    commit(tx).await?;
    Ok(Connected {
        id: account.to_string(),
        code: None,
    })
}
async fn register(ctx: &Context<'_>, mut input: Input) -> Result<Connected> {
    let provider = input.provider.as_deref().unwrap_or_default();
    let label = input.label.as_deref().unwrap_or_default().trim();
    if label.is_empty() || label.len() > 100 || label.chars().any(char::is_control) {
        return Err(bad("label"));
    }
    if input.action == "browser" {
        if !matches!(
            provider,
            "Audible" | "Goodreads" | "StoryGraph" | "Kindle" | "Letterboxd"
        ) || input.value.is_some()
        {
            return Err(bad("provider"));
        }
        return connect(ctx, provider, label, None).await;
    }
    let value = input.value.take().ok_or_else(|| bad("value"))?;
    let (grant, code) = match provider {
        "Goodreads" | "Letterboxd" => (
            Grant::Feed(feeds::validate(provider, value.trim()).ok_or_else(|| bad("value"))?),
            None,
        ),
        "Hardcover" => hardcover::start(value).await.ok_or_else(|| {
            coded(
                "Hardcover declined the device request. Check the public client ID.",
                ErrorCode::Unavailable,
            )
        })?,
        _ => return Err(bad("provider")),
    };
    connect(ctx, provider, label, Some((grant, code))).await
}
async fn connect(
    ctx: &Context<'_>,
    provider: &str,
    label: &str,
    session: Option<(Grant, Option<String>)>,
) -> Result<Connected> {
    let account = Uuid::now_v7();
    let mut tx = begin(ctx).await?;
    let (secret, code) = if let Some((grant, code)) = session {
        let vault = ctx.data::<Vault>()?;
        let secret =
            credentials::store_source_secret(&mut tx, vault, account.into(), grant.seal()?)
                .await
                .map_err(internal)?;
        (Some(secret), code)
    } else {
        (None, None)
    };
    let state = if secret.is_none() || code.is_some() {
        "waiting"
    } else {
        "queued"
    };
    let result=sqlx::query("insert into library.connection(id,provider,label,secret_id,state,next_run) values($1,$2,$3,$4,$5,now()+interval '5 seconds') on conflict(provider,label) do nothing")
        .bind(account).bind(provider).bind(label).bind(secret).bind(state).execute(&mut *tx).await.map_err(internal)?;
    if result.rows_affected() == 0 {
        return Err(coded(
            "This provider already has that label.",
            ErrorCode::Conflict,
        ));
    }
    audit(
        ctx,
        &mut tx,
        serde_json::json!({"account":account,"provider":provider,"operation":"connect"}),
    )
    .await?;
    commit(tx).await?;
    Ok(Connected {
        id: account.to_string(),
        code,
    })
}
async fn response(request: reqwest::RequestBuilder) -> Option<(u16, Vec<u8>)> {
    let mut reply = request.send().await.ok()?;
    let status = reply.status().as_u16();
    let mut bytes = Vec::new();
    while let Some(part) = reply.chunk().await.ok()? {
        if bytes.len() + part.len() > 5_000_000 {
            return None;
        }
        bytes.extend(part);
    }
    Some((status, bytes))
}
fn client() -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("Anima-Library/1.0 (https://anima.ing)")
        .build()
        .ok()
}
