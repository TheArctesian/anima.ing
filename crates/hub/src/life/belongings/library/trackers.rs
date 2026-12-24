//! Reviewed file imports. A source account label is local to a provider and contains no credentials.
use super::model::{Book, bad, id};
use crate::api_errors::{ErrorCode, coded, internal};
use async_graphql::{InputObject, Result, SimpleObject};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};

#[derive(InputObject)]
#[graphql(name = "LibraryImportInput")]
pub(super) struct Import {
    provider: String,
    account: String,
    external_id: String,
}
#[derive(SimpleObject, sqlx::FromRow)]
#[graphql(name = "LibraryImportLink")]
pub(super) struct Link {
    external_id: String,
    copy_id: String,
}
pub(super) async fn links(db: &PgPool, provider: &str, account: &str) -> Result<Vec<Link>> {
    sqlx::query_as("select external_id,copy_id::text from library.source_record where provider=$1 and account_name=$2 order by external_id")
    .bind(provider).bind(account.trim()).fetch_all(db).await.map_err(internal)
}
fn journal(b: &Book) -> Value {
    json!({"status":b.status,"finished":b.finished,"rating":b.rating})
}
pub(super) async fn prepare(
    conn: &mut PgConnection,
    b: &mut Book,
    source: Option<&Import>,
) -> Result<()> {
    let copy = id(&b.id)?;
    if source.is_some_and(|s| {
        !matches!(
            s.provider.as_str(),
            "Goodreads" | "Hardcover" | "Audible" | "Kindle" | "StoryGraph" | "Texts"
        ) || s.account.trim().is_empty()
            || s.account.len() > 100
            || s.external_id.trim().is_empty()
            || s.external_id.len() > 500
    }) {
        return Err(bad("tracker"));
    }
    if let Some(s) = source
        && let Some(key) = s.account.trim().strip_prefix("connected:")
    {
        let exists=sqlx::query_scalar::<_,bool>("select exists(select 1 from library.connection c join library.incoming i on c.id=i.account_id where c.id=$1 and c.provider=$2 and i.external_id=$3)")
            .bind(id(key)?).bind(&s.provider).bind(&s.external_id).fetch_one(&mut *conn).await.map_err(internal)?;
        if !exists || key != id(key)?.to_string() {
            return Err(bad("account"));
        }
    }
    if b.revision == 0 {
        return Ok(());
    }
    let previous=sqlx::query_scalar::<_,Value>("select jsonb_build_object('status',status,'rating',rating,'finished',finished) from library.journal where copy_id=$1 for update")
        .bind(copy).fetch_optional(&mut *conn).await.map_err(internal)?.ok_or_else(||bad("id"))?;
    if source.is_some() {
        let overrides = sqlx::query_scalar::<_, Value>(
            "select local_overrides from library.source_record where copy_id=$1",
        )
        .bind(copy)
        .fetch_all(conn)
        .await
        .map_err(internal)?;
        if overrides.iter().any(|v| v.get("rating").is_some()) {
            b.rating = previous["rating"].as_f64();
        }
        if overrides.iter().any(|v| v.get("status").is_some()) {
            previous["status"]
                .as_str()
                .unwrap_or_default()
                .clone_into(&mut b.status);
            b.finished = previous["finished"].as_str().map(str::to_owned);
        }
    } else {
        let next = journal(b);
        let mut changes = json!({});
        if previous["rating"] != next["rating"] {
            changes["rating"] = json!(true);
        }
        if previous["status"] != next["status"] || previous["finished"] != next["finished"] {
            changes["status"] = json!(true);
        }
        sqlx::query("update library.source_record set local_overrides=local_overrides || $2 where copy_id=$1")
        .bind(copy).bind(changes).execute(conn).await.map_err(internal)?;
    }
    Ok(())
}
pub(super) async fn record(conn: &mut PgConnection, b: &Book, s: &Import) -> Result<()> {
    let n=sqlx::query("insert into library.source_record(provider,account_name,external_id,copy_id,payload) values($1,$2,$3,$4,$5)
    on conflict(provider,account_name,external_id) do update set payload=excluded.payload where library.source_record.copy_id=excluded.copy_id")
    .bind(&s.provider).bind(s.account.trim()).bind(&s.external_id).bind(id(&b.id)?).bind(journal(b))
    .execute(conn).await.map_err(internal)?.rows_affected();
    if n == 0 {
        return Err(coded(
            "This account record already belongs to another copy.",
            ErrorCode::Conflict,
        ));
    }
    Ok(())
}
