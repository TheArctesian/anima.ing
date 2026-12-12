//! Trusted HTTP transport and egress budget for the sole raw Hosting page.

use std::sync::{Arc, OnceLock};

use async_graphql::Request;
use axum::{
    body::Body,
    http::{HeaderValue, StatusCode, header::CACHE_CONTROL},
    response::{IntoResponse, Response},
};
use futures_util::StreamExt as _;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::fleet::{
    access::{Identity, Scope, TokenKind},
    events::ActorKind,
};

/// The HTTP route sets this on an HTTP JSON POST after parsing exactly one request.
pub(crate) struct HttpPost;

/// Only the exact reviewed operation may reach the resolver that copies raw text.
pub(crate) struct RawPage;

const PAGE: &str = include_str!("container-follow.graphql");
const MAX_IN_FLIGHT: usize = 8;

#[derive(Default)]
pub(super) struct Egress {
    private: bool,
    permit: Option<OwnedSemaphorePermit>,
}

pub(super) fn candidate(identity: &Identity) -> bool {
    identity.scope() == Scope::Write
        && matches!(
            identity.kind(),
            TokenKind::Login | TokenKind::Browser | TokenKind::CommandLine
        )
        && (identity.kind() != TokenKind::CommandLine || identity.linked_command_line())
        && identity
            .operator()
            .is_some_and(|operator| operator.actor.kind() == ActorKind::User)
}

pub(super) fn admit(request: &mut Request, candidate: bool) -> Result<Egress, Response> {
    request.data.insert(HttpPost);
    if request.query.trim() != PAGE.trim()
        || request
            .operation_name
            .as_deref()
            .is_some_and(|name| name != "ContainerFollowPage")
    {
        return Ok(Egress::default());
    }
    if !candidate {
        return Ok(Egress {
            private: true,
            permit: None,
        });
    }
    static LIMIT: OnceLock<Arc<Semaphore>> = OnceLock::new();
    let permit = LIMIT
        .get_or_init(|| Arc::new(Semaphore::new(MAX_IN_FLIGHT)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| {
            (
                StatusCode::TOO_MANY_REQUESTS,
                [(CACHE_CONTROL, "private, no-store")],
            )
                .into_response()
        })?;
    request.data.insert(RawPage);
    Ok(Egress {
        private: true,
        permit: Some(permit),
    })
}

pub(super) fn respond(mut response: Response, page: Egress) -> Response {
    if page.private {
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    }
    let Some(permit) = page.permit else {
        return response;
    };
    let (head, body) = response.into_parts();
    let stream = body.into_data_stream().map(move |item| {
        let _permit = &permit;
        item
    });
    Response::from_parts(head, Body::from_stream(stream))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_page_proof_is_exclusive_to_the_fixed_operation() {
        for query in [
            PAGE.replace("text", "a: text b: text"),
            PAGE.replace("text", "...Extra\ntext"),
            format!("{PAGE}\nquery Else {{ __typename }}"),
        ] {
            assert!(!admit(&mut Request::new(query), true).unwrap().private);
        }
        let mut request = Request::new(PAGE);
        let denied = admit(&mut request, false).unwrap();
        assert!(denied.private && denied.permit.is_none());
        let permits: Vec<_> = (0..MAX_IN_FLIGHT)
            .map(|_| admit(&mut request, true).unwrap().permit.unwrap())
            .collect();
        assert_eq!(
            admit(&mut request, true).err().unwrap().status(),
            StatusCode::TOO_MANY_REQUESTS
        );
        drop(permits);
        assert!(admit(&mut request, true).unwrap().permit.is_some());
    }
}
