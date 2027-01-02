//! The routes of the gateway, which only the model address of a computer calls (MGW-001, MGW-002).
//! Its credential is bound to one device. No cookie, login or API key opens them.

use std::sync::Arc;

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, header::CACHE_CONTROL},
    response::{IntoResponse as _, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    connection::{self, Connection},
    provider::Provider,
    receipt::Receipt,
    refusal::{self, Refusal},
    relay::{Incoming, Relay},
    room::Room,
    upstream::{BedrockPath, Form},
};
use crate::{
    api_errors,
    clock::Clock,
    fleet::{compute::model_address, credentials::Vault, events::process_log},
    ids::DeviceId,
};

#[derive(Clone)]
struct Gateway {
    db: PgPool,
    clock: Arc<dyn Clock>,
    vault: Vault,
    provider: Arc<dyn Provider>,
    room: Room,
}

/// The list of the cloud models, and one route for each form of API.
pub fn router(
    (db, clock): (PgPool, Arc<dyn Clock>),
    vault: Vault,
    provider: Arc<dyn Provider>,
) -> Router {
    let gateway = Gateway {
        db,
        clock,
        vault,
        provider,
        room: Room::default(),
    };
    Router::new()
        .route("/gateway/v1/models", get(models))
        .route("/gateway/v1/chat/completions", post(chat_completions))
        .route("/gateway/v1/responses", post(responses))
        .route("/gateway/v1/messages", post(messages))
        // The relay counts the bytes itself, for each request and for all of them.
        .layer(DefaultBodyLimit::disable())
        .with_state(gateway)
}

async fn chat_completions(
    State(gateway): State<Gateway>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    gateway.pass(Form::ChatCompletions, headers, body).await
}

async fn responses(State(gateway): State<Gateway>, headers: HeaderMap, body: Body) -> Response {
    gateway.pass(Form::Responses, headers, body).await
}

async fn messages(State(gateway): State<Gateway>, headers: HeaderMap, body: Body) -> Response {
    gateway.pass(Form::Messages, headers, body).await
}

async fn models(State(gateway): State<Gateway>, headers: HeaderMap) -> Response {
    let listed = async {
        gateway.computer(&headers).await?;
        let connections = connection::all(&gateway.db).await.map_err(failed)?;
        Ok(connections.iter().flat_map(entries).collect::<Vec<_>>())
    };
    match listed.await {
        Ok(data) => (
            [(CACHE_CONTROL, "no-store")],
            Json(json!({ "object": "list", "data": data })),
        )
            .into_response(),
        Err(refusal) => Refusal::answer(refusal, Form::ChatCompletions),
    }
}

/// The models of one provider, each with the forms of API that it takes (MGW-007, MGW-021).
fn entries(connection: &Connection) -> impl Iterator<Item = Value> {
    let takes = |form: &Form| {
        let endpoint = connection.upstream.endpoint(*form, BedrockPath::V1);
        endpoint.is_some()
    };
    let forms: Vec<_> = Form::ALL.iter().filter(|form| takes(form)).collect();
    let forms: Vec<_> = forms.into_iter().map(|form| form.as_str()).collect();
    connection.models.iter().map(move |model| {
        json!({
            "id": format!("{}/{model}", connection.name),
            "object": "model",
            "created": connection.connected_at.timestamp(),
            "owned_by": connection.name,
            "forms": forms,
        })
    })
}

/// The cause goes to the log of the hub by its kind only, and the program gets fixed words.
fn failed(error: impl std::error::Error + Send + Sync + 'static) -> Refusal {
    let error = api_errors::internal(error).into_server_error(async_graphql::Pos::default());
    process_log::log_failure(&error);
    refusal::HUB
}

impl Gateway {
    async fn computer(&self, headers: &HeaderMap) -> Result<DeviceId, Refusal> {
        model_address::computer_of(&self.db, headers)
            .await
            .map_err(failed)?
            .ok_or(refusal::CREDENTIAL)
    }

    async fn pass(&self, form: Form, headers: HeaderMap, body: Body) -> Response {
        let sent = async {
            let computer = self.computer(&headers).await?;
            // Without a place there is no record, so a flood writes nothing.
            let place = self.room.enter(computer)?;
            let receipt = Receipt::start(&self.db, &self.clock, (computer, form), place);
            let relay = Relay {
                db: &self.db,
                vault: &self.vault,
                provider: &*self.provider,
                room: &self.room,
            };
            let incoming = Incoming {
                form,
                headers,
                body,
            };
            relay.send(incoming, receipt).await
        };
        sent.await
            .unwrap_or_else(|refusal: Refusal| refusal.answer(form))
    }
}
