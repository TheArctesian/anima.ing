//! Local profiles submit only normalized rows under the operator's Anima login.
use super::{Input, ReadingEntry, bad, internal, reconcile};
use crate::life::belongings::library::model::isbn;
use async_graphql::Result;
use sqlx::PgConnection;
use std::collections::HashSet;
use uuid::Uuid;

pub(super) async fn update(
    db: &mut PgConnection,
    account: Uuid,
    provider: &str,
    input: &Input,
) -> Result<()> {
    if input.provider.as_deref() != Some(provider) {
        return Err(bad("provider"));
    }
    let (state, minutes) = match input.action.as_str() {
        "publish" => {
            let rows = parse(provider, input.value.as_deref().unwrap_or_default())?;
            reconcile::store(db, account, provider, &rows)
                .await
                .map_err(internal)?;
            ("ready", 360_i32)
        }
        "expired" => ("expired", 0),
        "retry" => ("retry", 30),
        _ => return Err(bad("action")),
    };
    sqlx::query(
        "update library.connection set state=$2,next_run=now()+make_interval(mins=>$3),
        checked=case when $2='ready' then now() else checked end where id=$1",
    )
    .bind(account)
    .bind(state)
    .bind(minutes)
    .execute(db)
    .await
    .map_err(internal)?;
    Ok(())
}

fn parse(provider: &str, value: &str) -> Result<Vec<ReadingEntry>> {
    if value.len() > 800_000 {
        return Err(bad("value"));
    }
    let mut rows: Vec<ReadingEntry> = serde_json::from_str(value).map_err(|_| bad("value"))?;
    let mut seen = HashSet::new();
    if rows.is_empty() || rows.len() > 2500 {
        return Err(bad("value"));
    }
    for row in &mut rows {
        if !seen.insert(row.external_id.clone()) || !valid(row, provider == "Letterboxd") {
            return Err(bad("entry"));
        }
        if let Some(raw) = &row.isbn {
            row.isbn = Some(isbn(raw).ok_or_else(|| bad("isbn"))?);
        }
    }
    Ok(rows)
}

fn valid(row: &ReadingEntry, film: bool) -> bool {
    let text = |s: &str| s.len() <= 500 && !s.chars().any(char::is_control);
    let day = row.finished.as_ref().is_none_or(|s| {
        s.parse::<chrono::NaiveDate>()
            .is_ok_and(|d| d.to_string() == *s && s.len() == 10 && !s.starts_with("0000"))
    });
    text(&row.external_id)
        && !row.external_id.trim().is_empty()
        && text(&row.title)
        && !row.title.trim().is_empty()
        && text(&row.author)
        && day
        && row.rating.is_none_or(|n| (0.0..=5.0).contains(&n))
        && if film {
            row.finished.is_some()
                && row.released.is_some_and(|y| (1800..=9999).contains(&y))
                && row.status.is_none()
                && row.isbn.is_none()
        } else {
            row.released.is_none()
                && matches!(
                    row.status.as_deref(),
                    None | Some("unread" | "reading" | "finished" | "stopped")
                )
                && (row.finished.is_none() || row.status.as_deref() == Some("finished"))
        }
}
