//! The refusals of the gateway: fixed words, in the error form of the request (RTR-016). None
//! holds a part of the request, the key or the text of a provider (MGW-005).

use axum::{
    Json,
    http::{StatusCode, header::RETRY_AFTER},
    response::{IntoResponse as _, Response},
};
use serde_json::json;

use super::upstream::Form;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Refusal {
    pub status: StatusCode,
    pub code: &'static str,
    message: &'static str,
}

const fn refusal(status: StatusCode, code: &'static str, message: &'static str) -> Refusal {
    Refusal {
        status,
        code,
        message,
    }
}

pub(super) const CREDENTIAL: Refusal = refusal(
    StatusCode::UNAUTHORIZED,
    "key_wrong",
    "The credential of this computer is missing or wrong.",
);
pub(super) const QUEUE_FULL: Refusal = refusal(
    StatusCode::TOO_MANY_REQUESTS,
    "queue_full",
    "Too many requests for cloud models run at this hub.",
);
pub(super) const TOO_LARGE: Refusal = refusal(
    StatusCode::PAYLOAD_TOO_LARGE,
    "too_large",
    "The request is larger than the hub takes.",
);
pub(super) const BODY_TIMEOUT: Refusal = refusal(
    StatusCode::REQUEST_TIMEOUT,
    "body_timeout",
    "The body of the request did not arrive in time.",
);
pub(super) const BODY_INVALID: Refusal = refusal(
    StatusCode::BAD_REQUEST,
    "body_invalid",
    "The body of the request must be a JSON object with a model.",
);
/// The caller went away during the upload, so nobody reads this.
pub(super) const BROKEN_OFF: Refusal = refusal(
    StatusCode::BAD_REQUEST,
    "cancelled",
    "The body of the request broke off.",
);
pub(super) const MEMBER: Refusal = refusal(
    StatusCode::BAD_REQUEST,
    "member_refused",
    "The gateway takes no list of other models and no background request.",
);
pub(super) const MODEL_UNKNOWN: Refusal = refusal(
    StatusCode::NOT_FOUND,
    "model_unknown",
    "No connected provider offers a model of this name.",
);
pub(super) const UNSUPPORTED: Refusal = refusal(
    StatusCode::BAD_REQUEST,
    "endpoint_unsupported",
    "The provider of this model does not support this API.",
);
pub(super) const PROVIDER_KEY: Refusal = refusal(
    StatusCode::BAD_GATEWAY,
    "provider_key",
    "The provider refused the key that the hub holds. Connect the provider again.",
);
pub(super) const PROVIDER_UNREACHABLE: Refusal = refusal(
    StatusCode::BAD_GATEWAY,
    "provider_unreachable",
    "The provider cannot be reached.",
);
pub(super) const PROVIDER_FAILED: Refusal = refusal(
    StatusCode::BAD_GATEWAY,
    "provider_failed",
    "The provider did not answer as expected.",
);
pub(super) const HUB: Refusal = refusal(
    StatusCode::INTERNAL_SERVER_ERROR,
    "hub_failed",
    "The hub could not send the request.",
);

impl Refusal {
    pub fn answer(self, form: Form) -> Response {
        let error = json!({ "type": "anima_refusal", "code": self.code, "message": self.message });
        let body = match form {
            Form::Messages => json!({ "type": "error", "error": error }),
            Form::ChatCompletions | Form::Responses => json!({ "error": error }),
        };
        let mut response = (self.status, Json(body)).into_response();
        if self == QUEUE_FULL {
            response.headers_mut().insert(RETRY_AFTER, 5.into());
        }
        response
    }
}
