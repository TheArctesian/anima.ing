//! WS-07 and WS-09. Preserve the forge budget and read identity.
use crate::{
    api_errors::schema_dependency,
    clock::Clock,
    engine::sources::Keep,
    work::projects::forge::{self, Asked, ForgeRead},
};
use async_graphql::{Context, Result, SimpleObject};
use chrono::Days;
use provider_github::live::commits;
use std::{collections::HashSet, sync::Arc};
const CACHE: Keep = Keep::for_seconds(60);

#[derive(SimpleObject)]
pub(super) struct CommitActivity {
    days: Vec<CommitDay>,
    partial: bool,
}
#[derive(SimpleObject)]
struct CommitDay {
    date: String,
    count: i32,
}

pub(super) async fn activity(
    ctx: &Context<'_>,
    asked: &Asked,
    head: Option<&commits::Commit>,
    stale: bool,
) -> Result<CommitActivity> {
    let today = schema_dependency::<Arc<dyn Clock>>(ctx)?.now().date_naive();
    let start = today - Days::new(27);
    let mut result = CommitActivity {
        days: (0..28)
            .map(|i| CommitDay {
                date: (start + Days::new(i)).to_string(),
                count: 0,
            })
            .collect(),
        partial: stale,
    };
    let Some(head) = head else { return Ok(result) };
    let since = format!("{start}T00:00:00Z");
    let mut seen = HashSet::new();
    for page in 1..=u32::MAX {
        let before = seen.len();
        let request = commits::window_request(&asked.target.name, &head.sha, &since, page);
        let Some(reply) =
            forge::read(ctx, &asked.target, request, CACHE.fresh(asked.fresh)).await?
        else {
            result.partial = true;
            break;
        };
        result.partial |= reply.stale();
        let rows = forge::parsed(&reply, commits::list_parse)?;
        let last = rows.len() < forge::GITHUB_PAGE;
        for row in rows {
            let index = (row.committed_at.date_naive() - start).num_days();
            if seen.insert(row.sha)
                && let Ok(i) = usize::try_from(index)
                && let Some(day) = result.days.get_mut(i)
            {
                day.count += 1;
            }
        }
        if last {
            break;
        }
        if seen.len() == before || page == u32::MAX {
            result.partial = true;
            break;
        }
    }
    Ok(result)
}

#[derive(SimpleObject)]
pub(super) struct CommitDiff {
    files: Vec<CommitFile>,
    truncated: bool,
    read: ForgeRead,
}
#[derive(SimpleObject)]
struct CommitFile {
    path: String,
    status: String,
    additions: i32,
    deletions: i32,
    patch: Option<String>,
    truncated: bool,
}

fn file(row: commits::FileChange, budget: &mut usize) -> CommitFile {
    let mut patch = row.patch.as_deref().map(redaction::redact_text);
    let mut truncated = false;
    if let Some(value) = patch.as_mut() {
        let length = value.floor_char_boundary((*budget).min(8192));
        truncated = length < value.len();
        value.truncate(length);
        *budget -= length;
    }
    CommitFile {
        path: forge::text::capped(row.filename, 1024),
        status: forge::text::capped(row.status, 32),
        additions: row.additions,
        deletions: row.deletions,
        patch,
        truncated,
    }
}

pub(super) async fn diff(
    ctx: &Context<'_>,
    asked: &Asked,
    sha: &str,
) -> Result<Option<CommitDiff>> {
    crate::fleet::access::operator_only(ctx, "codeFile")?;
    let request = commits::diff_request(&asked.target.name, sha);
    let Some(reply) = forge::read(ctx, &asked.target, request, Keep::never()).await? else {
        return Ok(None);
    };
    let result = forge::parsed(&reply, commits::diff_parse)?;
    if result.sha != sha {
        return Err(forge::unusable());
    }
    let mut budget = 65536;
    let truncated = result.files.len() > 30;
    let files = result
        .files
        .into_iter()
        .take(30)
        .map(|row| file(row, &mut budget))
        .collect();
    Ok(Some(CommitDiff {
        files,
        truncated,
        read: forge::stamp(&reply),
    }))
}
