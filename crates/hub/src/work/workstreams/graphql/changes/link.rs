//! Finds what the person links to a piece: a thing that does not exist is not linked (WKS-004).

use std::sync::Arc;

use async_graphql::{Context, Result};
use uuid::Uuid;

use super::super::{
    error::{bad_id, to_graphql},
    input::WorkstreamLinkInput,
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, invalid, pool, schema_dependency},
    fleet::agent_threads,
    ids::{RepositoryId, WorkstreamPieceId},
    work::workstreams::{
        self, Error,
        facts::Forge,
        model::{Found, Link, Piece},
    },
};

/// The one thing that the input names, once the hub or GitHub said that it exists.
pub(super) async fn found(
    ctx: &Context<'_>,
    piece: WorkstreamPieceId,
    input: &WorkstreamLinkInput,
) -> Result<Link> {
    match (
        &input.thread_id,
        input.pull_request_number,
        input.issue_number,
    ) {
        (Some(id), None, None) => {
            let id: Uuid = id.parse().map_err(|_| bad_id("link.threadId"))?;
            thread(ctx, id).await
        }
        (None, Some(number), None) => pull_request(ctx, piece, number).await,
        (None, None, Some(number)) => issue(ctx, piece, number).await,
        _ => Err(invalid(&[FieldError::new(
            "link",
            "Give one of threadId, pullRequestNumber and issueNumber.",
        )])),
    }
}

async fn thread(ctx: &Context<'_>, id: Uuid) -> Result<Link> {
    let known = agent_threads::activity(pool(ctx)?, &[id]).await;
    let known = known.map_err(|error| to_graphql(Error::Database(error)))?;
    if known.contains_key(&id) {
        Ok(Link::Thread(id))
    } else {
        Err(to_graphql(Error::NoThread))
    }
}

async fn pull_request(ctx: &Context<'_>, piece: WorkstreamPieceId, number: i32) -> Result<Link> {
    let (repository, piece) = place(ctx, piece, ("link.pullRequestNumber", number)).await?;
    let before = piece.pull_request.map_or(0, |linked| linked.revision);
    let forge = schema_dependency::<Arc<dyn Forge>>(ctx)?;
    match forge.pull_request(ctx, repository, number).await? {
        Some(seen) => Ok(Link::PullRequest(Found {
            number,
            seen,
            before,
        })),
        None => Err(missing("GitHub has no such pull request.")),
    }
}

async fn issue(ctx: &Context<'_>, piece: WorkstreamPieceId, number: i32) -> Result<Link> {
    let (repository, _) = place(ctx, piece, ("link.issueNumber", number)).await?;
    let forge = schema_dependency::<Arc<dyn Forge>>(ctx)?;
    if forge.has_issue(ctx, repository, number).await? {
        Ok(Link::Issue(number))
    } else {
        Err(missing("GitHub has no such issue."))
    }
}

fn missing(words: &'static str) -> async_graphql::Error {
    coded(words, ErrorCode::NotFound)
}

/// The piece as it is before the read of GitHub, and its repository, which holds the pull request
/// and the issue.
async fn place(
    ctx: &Context<'_>,
    piece: WorkstreamPieceId,
    (field, number): (&'static str, i32),
) -> Result<(RepositoryId, Piece)> {
    if number < 1 {
        return Err(invalid(&[FieldError::new(field, "Use 1 or more.")]));
    }
    let (_, piece) = workstreams::piece(pool(ctx)?, piece)
        .await
        .map_err(to_graphql)?;
    let missing = || invalid(&[FieldError::new(field, "The piece has no repository.")]);
    let repository = piece.outline.repository.ok_or_else(missing)?;
    Ok((repository, piece))
}
