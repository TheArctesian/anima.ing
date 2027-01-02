//! One request for a cloud model: from the model address of a computer, with the key of the
//! upstream, to its provider and back (MGW-001 to MGW-006). No part of it is logged or kept.

use std::{io, time::Duration};

use axum::{
    body::{Body, Bytes},
    http::{
        HeaderMap, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, RETRY_AFTER, X_CONTENT_TYPE_OPTIONS},
    },
    response::Response,
};
use futures_util::{StreamExt as _, stream};
use reqwest::Url;
use tokio::time::{Instant, timeout, timeout_at};

use super::{
    connection::{self, Connection},
    guard::Guard,
    key,
    provider::{Opened, Parts, Provider},
    receipt::Receipt,
    refusal::{self, Refusal},
    request::{Asked, Invalid},
    room::Room,
    upstream::{BedrockPath, Form},
};
use crate::fleet::{
    cloud_servers::providers::{Call, Method},
    credentials::{Secret, Vault},
};

const MOST_ERROR: usize = 1 << 20;
const BODY_TIME: Duration = Duration::from_secs(60);
/// A model can think for minutes before the first byte of an answer that is not a stream.
const ANSWER_TIME: Duration = Duration::from_secs(600);
/// One answer as a whole. A provider that drips bytes cannot keep a place without end.
const STREAM_TIME: Duration = Duration::from_hours(1);
const ANTHROPIC_VERSION: &str = "anthropic-version";
const ANTHROPIC_BETA: &str = "anthropic-beta";
const MOST_HEADER: usize = 1024;

pub(super) struct Relay<'a> {
    pub db: &'a sqlx::PgPool,
    pub vault: &'a Vault,
    pub provider: &'a dyn Provider,
    pub room: &'a Room,
}

/// What the program sent, for one form of API.
pub(super) struct Incoming {
    pub form: Form,
    pub headers: HeaderMap,
    pub body: Body,
}

impl Relay<'_> {
    /// The answer for the program. `receipt` goes with the parts of the answer.
    pub async fn send(
        &self,
        incoming: Incoming,
        mut receipt: Receipt,
    ) -> Result<Response, Refusal> {
        match self.open(incoming, &mut receipt).await {
            Ok((opened, key)) => answer(opened, Guard::new(key), receipt).await,
            Err(refusal) => {
                receipt.refused(refusal);
                Err(refusal)
            }
        }
    }

    async fn open(
        &self,
        incoming: Incoming,
        receipt: &mut Receipt,
    ) -> Result<(Opened, Secret), Refusal> {
        let Incoming {
            form,
            headers,
            body,
        } = incoming;
        let (body, held) = timeout(BODY_TIME, self.room.read(&receipt.place.bytes, body))
            .await
            .map_err(|_| refusal::BODY_TIMEOUT)??;
        let asked = Asked::read(&body).map_err(|invalid| match invalid {
            Invalid::Body => refusal::BODY_INVALID,
            Invalid::Member => refusal::MEMBER,
        })?;
        drop(body);
        let connection = self.offering(&asked).await?;
        receipt.of(&connection.name, &asked.model);
        let key = connection::key(self.db, self.vault, &connection)
            .await
            .map_err(|error| match error {
                connection::Error::KeyElsewhere => refusal::PROVIDER_KEY,
                _ => refusal::HUB,
            })?;
        let body = asked.for_provider().map_err(|_| refusal::BODY_INVALID)?;
        let request = Outgoing {
            connection: &connection,
            form,
            headers: &headers,
            key: &key,
        };
        let opened = self.try_paths(&request, body).await?;
        drop(held);
        Ok((opened, key))
    }

    async fn offering(&self, asked: &Asked) -> Result<Connection, Refusal> {
        let connection = connection::named(self.db, &asked.upstream)
            .await
            .map_err(|error| match error {
                connection::Error::Unknown => refusal::MODEL_UNKNOWN,
                _ => refusal::HUB,
            })?;
        let offered = connection.models.contains(&asked.model);
        offered.then_some(connection).ok_or(refusal::MODEL_UNKNOWN)
    }

    /// Bedrock has each model below one of two paths and says 404 at the other one, before it
    /// does any work. Each other upstream has one path.
    async fn try_paths(&self, request: &Outgoing<'_>, body: Vec<u8>) -> Result<Opened, Refusal> {
        let first = request.address(BedrockPath::V1)?;
        let second = request.address(BedrockPath::OpenAiV1)?;
        if first == second {
            return self.ask(request.call(first, body)?).await;
        }
        let opened = self.ask(request.call(first, body.clone())?).await?;
        if opened.status == 404 {
            return self.ask(request.call(second, body)?).await;
        }
        Ok(opened)
    }

    async fn ask(&self, call: Call) -> Result<Opened, Refusal> {
        match timeout(ANSWER_TIME, self.provider.open(call)).await {
            Ok(Ok(opened)) => Ok(opened),
            Ok(Err(_)) | Err(_) => Err(refusal::PROVIDER_UNREACHABLE),
        }
    }
}

struct Outgoing<'a> {
    connection: &'a Connection,
    form: Form,
    headers: &'a HeaderMap,
    key: &'a Secret,
}

impl Outgoing<'_> {
    fn address(&self, path: BedrockPath) -> Result<Url, Refusal> {
        let address = self.connection.upstream.endpoint(self.form, path);
        address.ok_or(refusal::UNSUPPORTED)
    }

    /// Only the headers of this list go to the provider (MGW-003).
    fn call(&self, address: Url, body: Vec<u8>) -> Result<Call, Refusal> {
        let upstream = &self.connection.upstream;
        let call = Call::new(Method::Post, address.into()).header("accept-encoding", "identity");
        let key = std::str::from_utf8(self.key.expose()).map_err(|_| refusal::PROVIDER_KEY)?;
        let mut call =
            key::signed(call, upstream.key_header(self.form), key).body("application/json", body);
        if self.form == Form::Messages {
            let version = self.header(ANTHROPIC_VERSION);
            call = call.header(ANTHROPIC_VERSION, version.unwrap_or(key::ANTHROPIC_VERSION));
            if let Some(beta) = self.header(ANTHROPIC_BETA) {
                call = call.header(ANTHROPIC_BETA, beta);
            }
        }
        Ok(call)
    }

    fn header(&self, name: &str) -> Option<&str> {
        let value = self.headers.get(name)?.to_str().ok()?;
        (value.len() <= MOST_HEADER).then_some(value)
    }
}

/// Hands the answer on. Only JSON and events pass, so no page of a provider has the origin of
/// the hub.
async fn answer(opened: Opened, guard: Guard, mut receipt: Receipt) -> Result<Response, Refusal> {
    let media = opened.content_type.as_deref().unwrap_or_default();
    let media = media.split(';').next().unwrap_or_default().trim();
    let stream = media.eq_ignore_ascii_case("text/event-stream");
    let json = media.eq_ignore_ascii_case("application/json");
    let refuse = |mut receipt: Receipt, refusal: Refusal| {
        receipt.refused(refusal);
        Err(refusal)
    };
    match opened.status {
        200..=299 if stream || json => {
            receipt.answered(stream);
            let parts = passing(opened.parts, guard, receipt);
            respond(opened.status, stream, None, Body::from_stream(parts))
        }
        // A program would read 401 as a fault of its own key.
        401 => refuse(receipt, refusal::PROVIDER_KEY),
        400..=599 if json => match whole(opened.parts).await {
            Some(text) if !guard.in_error(&text) => {
                receipt.ended("failed");
                respond(opened.status, false, opened.retry_after, text.into())
            }
            _ => refuse(receipt, refusal::PROVIDER_FAILED),
        },
        _ => refuse(receipt, refusal::PROVIDER_FAILED),
    }
}

fn respond(
    status: u16,
    stream: bool,
    retry_after: Option<u32>,
    body: Body,
) -> Result<Response, Refusal> {
    let media = if stream {
        "text/event-stream"
    } else {
        "application/json"
    };
    let mut response = Response::builder()
        .status(StatusCode::from_u16(status).map_err(|_| refusal::PROVIDER_FAILED)?)
        .header(CONTENT_TYPE, media)
        .header(CACHE_CONTROL, "no-store")
        .header(X_CONTENT_TYPE_OPTIONS, "nosniff")
        // A proxy in front of the hub must not hold the parts of a stream.
        .header("x-accel-buffering", "no");
    if let Some(seconds) = retry_after {
        response = response.header(RETRY_AFTER, seconds);
    }
    response.body(body).map_err(|_| refusal::HUB)
}

async fn whole(mut parts: Parts) -> Option<Bytes> {
    let mut text = Vec::new();
    let read = async {
        while let Some(part) = parts.next().await {
            let part = part.ok()?;
            if part.len() > MOST_ERROR - text.len() {
                return None;
            }
            text.extend_from_slice(&part);
        }
        Some(())
    };
    timeout(BODY_TIME, read).await.ok()??;
    Some(text.into())
}

struct Passing {
    parts: Parts,
    guard: Guard,
    receipt: Receipt,
    until: Instant,
}

/// Each part goes on when it arrives. When the caller goes away, the stream is dropped, and the
/// connection to the provider with it (MGW-006).
fn passing(
    parts: Parts,
    guard: Guard,
    receipt: Receipt,
) -> impl stream::Stream<Item = io::Result<Bytes>> {
    let passing = Passing {
        parts,
        guard,
        receipt,
        until: Instant::now() + STREAM_TIME,
    };
    stream::unfold(Some(passing), |passing| async {
        let mut passing = passing?;
        let now = Instant::now();
        let deadline = passing.until.min(now + ANSWER_TIME);
        let part = match timeout_at(deadline, passing.parts.next()).await {
            // A part that is ready comes before the deadline is looked at.
            _ if now >= passing.until => None,
            Ok(Some(Ok(part))) => passing.guard.pass(part).ok(),
            Ok(None) => {
                passing.receipt.ended("done");
                let rest = passing.guard.rest();
                passing.receipt.pass(&rest);
                return (!rest.is_empty()).then_some((Ok(rest), None));
            }
            Ok(Some(Err(_))) | Err(_) => None,
        };
        if let Some(part) = part {
            passing.receipt.pass(&part);
            return Some((Ok(part), Some(passing)));
        }
        passing.receipt.ended("failed");
        let broken = io::Error::other("the answer of the provider broke off");
        Some((Err(broken), None))
    })
}
