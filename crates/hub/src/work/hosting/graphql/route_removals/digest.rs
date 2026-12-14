//! Authenticate the reviewed route and endpoint without exposing hidden target material.

use async_graphql::{Context, Result};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::digest::{SHA256, digest};
use subtle::ConstantTimeEq as _;

use crate::{
    api_errors::{internal, schema_dependency},
    config::Config,
    fleet::credentials::Vault,
    ids::OperatorId,
    work::routes::Route,
};

use super::{Intent, store::Request};

pub(super) fn proposal(intent: &Intent) -> Result<ring::digest::Digest> {
    let input = serde_json::to_vec(&("anima/hosting/route-removal/proposal/v1", intent))
        .map_err(internal)?;
    Ok(digest(&SHA256, &input))
}

pub(super) fn review(
    ctx: &Context<'_>,
    owner: OperatorId,
    request: &Request,
    route: &Route,
) -> Result<ring::hmac::Tag> {
    let config = schema_dependency::<std::sync::Arc<Config>>(ctx)?;
    let target = (
        route.id,
        route.name.as_str(),
        route.kind.as_str(),
        route.access.as_str(),
        route.application,
        route.device,
        route.port,
        route.listen_port,
        &route.protocol,
        &route.redirect_to,
        route.address,
        route.certificate.is_some(),
    );
    let input = serde_json::to_vec(&(
        &config.public_origin,
        owner,
        request.id,
        request.revision,
        &request.proposal_digest,
        target,
    ))
    .map_err(internal)?;
    Ok(schema_dependency::<Vault>(ctx)?.route_removal_authenticator(&input))
}

pub(super) fn matches(expected: &[u8], submitted: &[u8; 32]) -> bool {
    bool::from(expected.ct_eq(submitted))
}

pub(super) fn encode(value: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(value)
}

pub(super) fn decode(value: &str) -> Option<[u8; 32]> {
    if value.len() != 43 {
        return None;
    }
    URL_SAFE_NO_PAD.decode(value).ok()?.try_into().ok()
}
