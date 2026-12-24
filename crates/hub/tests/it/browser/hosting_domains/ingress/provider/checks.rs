//! The checks of one attestation in the H184 model: pure functions of the evidence and the Hub
//! time. They never read the zone read of the verifier: a successful read is the same for a narrow
//! and a broad credential.

use chrono::{DateTime, Utc};

use super::attestation::{
    Attestation, Connector, DNS_READ, Effect, Resource, Statement, Token, ZONE_READ, Zone,
};

/// The only permissions that a credential may hold before enrollment. DNS writes are outside H115.
const PERMITTED: [&str; 2] = [ZONE_READ, DNS_READ];

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Part {
    Account,
    Token,
    Credential,
    Expiry,
    Policy,
    Zone,
    Connector,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    UntrustedVerifier,
    Unreadable,
    Incomplete(Part),
    Replayed,
    Superseded,
    Stale,
    RequesterUnavailable,
    CredentialMismatch,
    ZoneMismatch,
    AccountMismatch,
    ForeignConnector,
    Revoked,
    Expired,
    BroadResource,
    ExtraPermission,
}

/// The parts of a complete attestation.
pub(super) struct Facts<'a> {
    pub account: &'a str,
    pub token: &'a Token,
    pub credential: &'a str,
    pub expires_at: DateTime<Utc>,
    pub policy: &'a [Statement],
    pub zone: &'a Zone,
    pub connector: Option<&'a Connector>,
}

/// The life of one challenge on the Hub clock.
#[derive(Clone, Copy)]
pub(super) struct Window {
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// Each part that the mode needs, in a fixed order. The first missing part is the reason.
pub(super) fn complete(evidence: &Attestation, tunnel: bool) -> Result<Facts<'_>, Refusal> {
    let account = evidence
        .account
        .as_deref()
        .ok_or(Refusal::Incomplete(Part::Account))?;
    let token = evidence
        .token
        .as_ref()
        .ok_or(Refusal::Incomplete(Part::Token))?;
    let credential = evidence
        .credential
        .as_deref()
        .ok_or(Refusal::Incomplete(Part::Credential))?;
    // A token without expiry is incomplete only with option A of item c of OD-HOST-118.
    let expires_at = token.expires_at.ok_or(Refusal::Incomplete(Part::Expiry))?;
    let policy = evidence
        .policy
        .as_deref()
        .filter(|statements| !statements.is_empty())
        .ok_or(Refusal::Incomplete(Part::Policy))?;
    let zone = evidence
        .zone
        .as_ref()
        .ok_or(Refusal::Incomplete(Part::Zone))?;
    let connector = evidence.connector.as_ref();
    if tunnel && connector.is_none() {
        return Err(Refusal::Incomplete(Part::Connector));
    }
    Ok(Facts {
        account,
        token,
        credential,
        expires_at,
        policy,
        zone,
        connector,
    })
}

/// The challenge is within its life, and the verifier observed after its issue.
pub(super) fn fresh(
    window: Window,
    observed_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<(), Refusal> {
    if now >= window.expires_at || observed_at < window.issued_at || observed_at > now {
        return Err(Refusal::Stale);
    }
    Ok(())
}

/// The zone is the selected zone of the connection, and each member is of one provider account.
pub(super) fn bound(facts: &Facts<'_>, selected: Option<&str>) -> Result<(), Refusal> {
    if selected != Some(facts.zone.name.as_str()) {
        return Err(Refusal::ZoneMismatch);
    }
    if facts.zone.account != facts.account {
        return Err(Refusal::AccountMismatch);
    }
    if facts
        .connector
        .is_some_and(|connector| connector.account != facts.account)
    {
        return Err(Refusal::ForeignConnector);
    }
    Ok(())
}

pub(super) fn lifetime(facts: &Facts<'_>, now: DateTime<Utc>) -> Result<(), Refusal> {
    if !facts.token.active {
        return Err(Refusal::Revoked);
    }
    if facts.expires_at <= now || facts.token.not_before.is_some_and(|start| start > now) {
        return Err(Refusal::Expired);
    }
    Ok(())
}

/// Each allow statement names only the selected zone, then each names only the permitted reads. The
/// resources of all statements come first, so the first failed check is the reason. A deny statement
/// never makes a broad allow statement narrow.
pub(super) fn scope(facts: &Facts<'_>) -> Result<(), Refusal> {
    let allowed = || {
        facts
            .policy
            .iter()
            .filter(|statement| statement.effect == Effect::Allow)
    };
    let zone_only = |resource: &Resource| *resource == Resource::Zone(facts.zone.id.clone());
    if !allowed().all(|statement| statement.resources.iter().all(zone_only)) {
        return Err(Refusal::BroadResource);
    }
    let read_only = |name: &String| PERMITTED.contains(&name.as_str());
    if !allowed().all(|statement| statement.permissions.iter().all(read_only)) {
        return Err(Refusal::ExtraPermission);
    }
    Ok(())
}
