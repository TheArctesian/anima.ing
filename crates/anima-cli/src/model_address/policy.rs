use hyper::header::{AUTHORIZATION, HOST, ORIGIN};
use hyper::{HeaderMap, Method, StatusCode, Uri};

pub(super) const DESKTOP_ORIGIN: &str = "tauri://localhost";
const API_KEY: &str = "x-api-key";

#[derive(Clone, Copy)]
pub(super) enum Endpoint {
    Status(uuid::Uuid, bool),
    Models,
    Model,
    Chat,
    Messages,
    Responses,
}

impl Endpoint {
    pub fn from_request(method: &Method, uri: &Uri) -> Result<Self, Refusal> {
        // Claude Code adds this query. The feature itself is in the header `anthropic-beta`.
        let beta = uri.path() == "/v1/messages" && uri.query() == Some("beta=true");
        if (uri.query().is_some() && !beta) || uri.authority().is_some() {
            return Err(Refusal::UNKNOWN);
        }
        match (method, uri.path()) {
            (&Method::GET | &Method::DELETE, path) if path.starts_with("/anima/v1/requests/") => {
                let id = path
                    .strip_prefix("/anima/v1/requests/")
                    .and_then(|s| s.parse().ok())
                    .ok_or(Refusal::UNKNOWN)?;
                Ok(Self::Status(id, method == Method::DELETE))
            }
            (&Method::GET, "/v1/models") => Ok(Self::Models),
            (&Method::POST, "/v1/chat/completions") => Ok(Self::Chat),
            (&Method::POST, "/v1/messages") => Ok(Self::Messages),
            (&Method::POST, "/v1/responses") => Ok(Self::Responses),
            (&Method::GET, path) if path.starts_with("/v1/models/") => Ok(Self::Model),
            _ => Err(Refusal::UNKNOWN),
        }
    }

    pub fn runtime_path(self) -> Option<&'static str> {
        match self {
            Self::Chat => Some("/v1/chat/completions"),
            Self::Responses => Some("/v1/responses"),
            Self::Messages => Some("/v1/messages"),
            Self::Models | Self::Model | Self::Status(..) => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Refusal {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: &'static str,
}

impl Refusal {
    pub const KNOWN: Self = Self::new(
        StatusCode::CONFLICT,
        "request_known",
        "This request identifier is already in use.",
    );
    pub const REQUEST: Self = Self::new(
        StatusCode::BAD_REQUEST,
        "body_invalid",
        "Anima-Request must be one UUID.",
    );
    pub const CANCELLED: Self = Self::new(
        StatusCode::CONFLICT,
        "cancelled",
        "The caller cancelled this request.",
    );
    pub const WAIT: Self = Self::new(
        StatusCode::BAD_REQUEST,
        "wait_refused",
        "Anima-Wait must be a whole number from 0 to 900.",
    );
    pub const TIMEOUT: Self = Self::new(
        StatusCode::GATEWAY_TIMEOUT,
        "wait_timeout",
        "The model did not become ready before the deadline.",
    );
    pub const BUSY: Self = Self::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "memory_busy",
        "The device memory is in use.",
    );
    pub const FIT: Self = Self::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "does_not_fit",
        "This model exceeds the device budget.",
    );
    pub const KEY: Self = Self::new(
        StatusCode::UNAUTHORIZED,
        "key_wrong",
        "The model key is missing or wrong.",
    );
    pub const HOST: Self = Self::new(
        StatusCode::MISDIRECTED_REQUEST,
        "host_refused",
        "The model address answers only to 127.0.0.1, localhost and ::1.",
    );
    pub const ORIGIN: Self = Self::new(
        StatusCode::FORBIDDEN,
        "origin_refused",
        "A web page cannot use the model address.",
    );
    pub const UNKNOWN: Self = Self::new(
        StatusCode::NOT_FOUND,
        "endpoint_unknown",
        "The model address has no such path.",
    );
    pub const MODEL_UNKNOWN: Self = Self::new(
        StatusCode::NOT_FOUND,
        "model_unknown",
        "No model or alias of this name is in the library.",
    );
    pub const NO_COPY: Self = Self::new(
        StatusCode::CONFLICT,
        "no_validated_copy",
        "The model has no validated copy on a node that can serve it.",
    );
    pub const UNSUPPORTED: Self = Self::new(
        StatusCode::BAD_REQUEST,
        "endpoint_unsupported",
        "The runtime of this model does not support this API.",
    );
    pub const TOO_LARGE: Self = Self::new(
        StatusCode::PAYLOAD_TOO_LARGE,
        "too_large",
        "The request is larger than the model address takes.",
    );
    pub const BODY_TIMEOUT: Self = Self::new(
        StatusCode::REQUEST_TIMEOUT,
        "body_timeout",
        "The body of the request did not arrive in time.",
    );
    pub const BODY_INVALID: Self = Self::new(
        StatusCode::BAD_REQUEST,
        "body_invalid",
        "The body of the request must be a JSON object.",
    );
    pub const QUEUE_FULL: Self = Self::new(
        StatusCode::TOO_MANY_REQUESTS,
        "queue_full",
        "Too many requests wait at this model address.",
    );
    pub const NODE: Self = Self::new(
        StatusCode::BAD_GATEWAY,
        "node_unreachable",
        "The model address cannot reach the server of the node safely.",
    );
    pub const NODE_UNKNOWN: Self = Self::new(
        StatusCode::NOT_FOUND,
        "node_unknown",
        "No device has this name or identifier.",
    );
    pub const NODE_AMBIGUOUS: Self = Self::new(
        StatusCode::CONFLICT,
        "node_ambiguous",
        "Two devices have this name; name the device by its identifier.",
    );
    pub const NODE_REMOTE: Self = Self::new(
        StatusCode::NOT_IMPLEMENTED,
        "node_remote",
        "This version serves models only from this computer.",
    );
    pub const NODE_OFF: Self = Self::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "node_off",
        "The node is off, or its last report is too old.",
    );
    pub const POLICY_STOPS: Self = Self::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "policy_stops",
        "The device policy of the node stops model work now.",
    );
    pub const LOAD_FAILED: Self = Self::new(
        StatusCode::BAD_GATEWAY,
        "load_failed",
        "The copy is not loaded on this computer.",
    );
    pub const HUB: Self = Self::new(
        StatusCode::BAD_GATEWAY,
        "hub_unreachable",
        "The hub does not answer.",
    );
    pub const HUB_OLD: Self = Self::new(
        StatusCode::NOT_IMPLEMENTED,
        "hub_old",
        "This hub cannot send requests to cloud models. Update the hub.",
    );

    const fn new(status: StatusCode, code: &'static str, message: &'static str) -> Self {
        Self {
            status,
            code,
            message,
        }
    }
}

pub(super) fn check_web(headers: &HeaderMap, port: u16) -> Result<bool, Refusal> {
    let mut hosts = headers.get_all(HOST).iter();
    let host = hosts
        .next()
        .and_then(|host| host.to_str().ok())
        .ok_or(Refusal::HOST)?;
    let local = ["127.0.0.1", "localhost", "[::1]"];
    if hosts.next().is_some() || !local.iter().any(|name| host == format!("{name}:{port}")) {
        return Err(Refusal::HOST);
    }
    let mut origins = headers.get_all(ORIGIN).iter();
    let Some(origin) = origins.next() else {
        return Ok(false);
    };
    if origin != DESKTOP_ORIGIN || origins.next().is_some() {
        return Err(Refusal::ORIGIN);
    }
    Ok(true)
}

pub(super) fn caller_key(headers: &HeaderMap) -> Result<&[u8], Refusal> {
    use subtle::ConstantTimeEq as _;

    let mut authorizations = headers.get_all(AUTHORIZATION).iter();
    let mut api_keys = headers.get_all(API_KEY).iter();
    let bearer = authorizations
        .next()
        .map(|value| {
            let bytes = value.as_bytes();
            let space = bytes
                .iter()
                .position(|byte| *byte == b' ')
                .ok_or(Refusal::KEY)?;
            let (scheme, rest) = bytes.split_at(space);
            let key = &rest[1..];
            if !scheme.eq_ignore_ascii_case(b"Bearer") || key.is_empty() {
                return Err(Refusal::KEY);
            }
            Ok(key)
        })
        .transpose()?;
    let api = api_keys.next().map(hyper::header::HeaderValue::as_bytes);
    if authorizations.next().is_some() || api_keys.next().is_some() {
        return Err(Refusal::KEY);
    }
    match (bearer, api) {
        (Some(one), Some(two)) if !bool::from(one.ct_eq(two)) => Err(Refusal::KEY),
        (Some(key), _) | (_, Some(key)) if !key.is_empty() => Ok(key),
        _ => Err(Refusal::KEY),
    }
}
