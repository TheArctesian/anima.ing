//! The approved local wildcard preview. The only observations come from the selected ingress.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::{fmt::Write as _, net::IpAddr};

use async_graphql::{Context, Enum, ID, Result, SimpleObject};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{HostingIngressEvidence, HostingIngressRecordKind, environment, principal, to_graphql};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, invalid, pool},
    config::Config,
    fleet::targets::AddressPolicy,
    work::{
        domains::ingress::{guidance::Guidance, store::preview},
        routes::{
            Settings,
            names::{NameRules, RouteName},
        },
    },
};

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingWildcardPreviewState {
    DesiredRecord,
    TargetUnconfigured,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingWildcardPreviewAction {
    PreviewOnly,
}

#[derive(SimpleObject)]
struct HostingWildcardDesiredRecord {
    owner: String,
    kind: HostingIngressRecordKind,
    value: String,
    ttl_seconds: Option<i32>,
}

#[derive(SimpleObject)]
struct HostingWildcardPreviewEvidence {
    ownership: HostingIngressEvidence,
    wildcard: HostingIngressEvidence,
    apex: HostingIngressEvidence,
    explicit_records: HostingIngressEvidence,
    delegation: HostingIngressEvidence,
    origin_reachability: HostingIngressEvidence,
    certificate_coverage: HostingIngressEvidence,
    serving: HostingIngressEvidence,
}

#[derive(SimpleObject)]
pub(super) struct HostingDomainWildcardPreview {
    connection_id: ID,
    zone: String,
    ingress_revision: i32,
    digest: String,
    state: HostingWildcardPreviewState,
    action: HostingWildcardPreviewAction,
    desired: Option<HostingWildcardDesiredRecord>,
    evidence: HostingWildcardPreviewEvidence,
}

pub(super) async fn read(
    ctx: &Context<'_>,
    connection_id: &ID,
    expected: i32,
) -> Result<Option<HostingDomainWildcardPreview>> {
    let who = principal(ctx, "hostingDomainWildcardPreview")?;
    let Ok(connection) = connection_id.parse::<Uuid>() else {
        return Ok(None);
    };
    if expected <= 0 {
        return Err(invalid(&[FieldError::new(
            "expectedIngressRevision",
            "Use the current positive ingress revision.",
        )]));
    }
    let env = environment(ctx)?;
    let Some(snapshot) = preview::read(pool(ctx)?, who, connection, env.clock)
        .await
        .map_err(to_graphql)?
    else {
        return Ok(None);
    };
    present(env.config, connection, expected, snapshot).map(Some)
}

fn present(
    config: &Config,
    connection: Uuid,
    expected: i32,
    snapshot: preview::Snapshot,
) -> Result<HostingDomainWildcardPreview> {
    let guidance = Guidance::derive(config, &snapshot.zone, snapshot.receipt.expected_revision);
    if snapshot.receipt.confirmed_revision != Some(expected)
        || guidance.digest != snapshot.receipt.digest
    {
        return Err(coded(
            "Review the current manual ingress before previewing a wildcard.",
            ErrorCode::Conflict,
        ));
    }
    let owner = wildcard_owner(config, &snapshot.zone)?;
    let digest = preview_digest(connection, expected, &owner, &guidance);
    let desired = guidance.target.map(|address| HostingWildcardDesiredRecord {
        owner,
        kind: match address {
            IpAddr::V4(_) => HostingIngressRecordKind::A,
            IpAddr::V6(_) => HostingIngressRecordKind::Aaaa,
        },
        value: address.to_string(),
        ttl_seconds: None,
    });
    let state = if desired.is_some() {
        HostingWildcardPreviewState::DesiredRecord
    } else {
        HostingWildcardPreviewState::TargetUnconfigured
    };
    Ok(HostingDomainWildcardPreview {
        connection_id: ID(connection.to_string()),
        zone: snapshot.zone,
        ingress_revision: expected,
        digest,
        state,
        action: HostingWildcardPreviewAction::PreviewOnly,
        desired,
        evidence: unobserved(),
    })
}

fn wildcard_owner(config: &Config, zone: &str) -> Result<String> {
    if !config.public_origin_given {
        return Err(namespace_unavailable());
    }
    let protected = Settings::new(config, AddressPolicy::default()).names;
    let rules = NameRules::default();
    let zone = RouteName::parse(zone, &rules).map_err(|_| namespace_unavailable())?;
    for configured in std::iter::once(&protected.hub).chain(&protected.cookie_domains) {
        let name = RouteName::parse(configured, &rules).map_err(|_| namespace_unavailable())?;
        if zone.intersects_dns_scope(&name) {
            return Err(coded(
                "The wildcard overlaps a protected Hub namespace.",
                ErrorCode::Forbidden,
            ));
        }
    }
    zone.wildcard_record_owner().map_err(|_| {
        invalid(&[FieldError::new(
            "connectionId",
            "The selected zone cannot hold this wildcard owner.",
        )])
    })
}

fn namespace_unavailable() -> async_graphql::Error {
    coded(
        "The protected Hub namespace is unavailable.",
        ErrorCode::Unavailable,
    )
}

fn unobserved() -> HostingWildcardPreviewEvidence {
    use HostingIngressEvidence::{Pending, Unknown};
    HostingWildcardPreviewEvidence {
        ownership: Pending,
        wildcard: Unknown,
        apex: Unknown,
        explicit_records: Unknown,
        delegation: Unknown,
        origin_reachability: Unknown,
        certificate_coverage: Unknown,
        serving: Unknown,
    }
}

fn preview_digest(connection: Uuid, revision: i32, owner: &str, guidance: &Guidance) -> String {
    let mut hash = Sha256::new();
    // The version also binds the fixed action, unknown evidence, and absent TTL of this preview.
    hash.update(b"anima-hosting-manual-wildcard-preview-v1\0");
    hash.update(connection.as_bytes());
    hash.update(revision.to_be_bytes());
    hash.update(guidance.digest.as_bytes());
    hash.update(owner.as_bytes());
    hash.update([0]);
    match guidance.target {
        Some(IpAddr::V4(address)) => {
            hash.update([4]);
            hash.update(address.octets());
        }
        Some(IpAddr::V6(address)) => {
            hash.update([6]);
            hash.update(address.octets());
        }
        None => hash.update([0]),
    }
    let mut digest = String::with_capacity(64);
    for byte in hash.finalize() {
        let _ = write!(digest, "{byte:02x}");
    }
    digest
}
