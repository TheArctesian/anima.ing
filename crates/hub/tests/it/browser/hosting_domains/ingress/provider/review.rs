//! The H184 model of the proposed review of provider evidence before enrollment. It is a test
//! device, not Hub code. It reads the real selected zone and the real requester key of a Hub
//! connection, and keeps credential revisions, challenges and receipts in the disposable schema of
//! `provider_evidence.sql`. Each assumption is in Section 6 of the H184 record. The review never
//! reads the zone read of the verifier: a successful read is the same for a narrow and a broad
//! credential.

use chrono::{DateTime, TimeDelta, Utc};
use ring::signature::{ED25519, UnparsedPublicKey};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{
    attestation::{Attestation, Signed, bind, hex},
    checks::{Refusal, Window, bound, complete, fresh, lifetime, scope},
};

/// The life of a challenge. The Hub clock measures it, so a restore of the database cannot extend it.
const LIFE: TimeDelta = TimeDelta::minutes(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    /// Manual DNS or a public origin: the credential reads one zone.
    Zone,
    /// A Cloudflare tunnel: the verifier also attests one connector of the zone's account.
    Tunnel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Receipt {
    pub id: Uuid,
    pub revision: i32,
}

#[derive(FromRow)]
struct Challenge {
    id: Uuid,
    connection_id: Uuid,
    revision: i32,
    current: i32,
    mode: String,
    requester_id: Option<Uuid>,
    issued_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    secret: String,
    zone: Option<String>,
}

/// What the receipt of an accepted attestation records.
struct Accepted<'a> {
    digest: &'a str,
    verifier: &'a str,
    observed_at: DateTime<Utc>,
    now: DateTime<Utc>,
}

pub(super) struct Review<'a> {
    pool: &'a PgPool,
    trusted: Vec<(String, Vec<u8>)>,
}

impl<'a> Review<'a> {
    /// The Hub side holds only the public keys of the verifiers that the operator pinned.
    pub fn new(pool: &'a PgPool, trusted: Vec<(String, Vec<u8>)>) -> Self {
        Self { pool, trusted }
    }

    /// A new provider credential for the connection. It supersedes each earlier revision at once.
    /// Its synthetic secret stands for the bytes that the Hub vault seals.
    pub async fn rotate(&self, connection: Uuid, mode: Mode, now: DateTime<Utc>) -> i32 {
        let mode = if mode == Mode::Tunnel {
            "tunnel"
        } else {
            "zone"
        };
        sqlx::query_scalar(
            "insert into h184.credentials (connection_id, revision, mode, secret, created_at)
             select $1, coalesce(max(revision), 0) + 1, $2,
                    'synthetic-' || $1::text || '-' || (coalesce(max(revision), 0) + 1), $3
             from h184.credentials where connection_id = $1
             returning revision",
        )
        .bind(connection)
        .bind(mode)
        .bind(now)
        .fetch_one(self.pool)
        .await
        .unwrap()
    }

    /// The synthetic secret of the current revision, which the operator also gives the verifier.
    pub async fn staged(&self, connection: Uuid) -> String {
        sqlx::query_scalar(
            "select secret from h184.credentials where connection_id = $1
             order by revision desc limit 1",
        )
        .bind(connection)
        .fetch_one(self.pool)
        .await
        .unwrap()
    }

    /// A one-use challenge for the current credential revision, for a current requester key only.
    pub async fn challenge(
        &self,
        connection: Uuid,
        requester: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Uuid, Refusal> {
        let permitted: bool = sqlx::query_scalar(
            "select exists (select 1 from access.api_tokens t join hosting_domains.requests r
             on r.operator_id = t.operator_id where t.id = $1 and r.id = $2
             and 'HOSTING_DOMAIN_REQUEST' = any(t.permissions))",
        )
        .bind(requester)
        .bind(connection)
        .fetch_one(self.pool)
        .await
        .unwrap();
        if !permitted {
            return Err(Refusal::RequesterUnavailable);
        }
        Ok(sqlx::query_scalar(
            "insert into h184.challenges (id, connection_id, revision, requester_id, issued_at, expires_at)
             select $1, $2, max(revision), $3, $4, $5 from h184.credentials where connection_id = $2
             returning id",
        )
        .bind(Uuid::new_v4())
        .bind(connection)
        .bind(requester)
        .bind(now)
        .bind(now + LIFE)
        .fetch_one(self.pool)
        .await
        .unwrap())
    }

    /// Accept one attestation, or refuse it with one fixed reason. Only the exact retry of an
    /// accepted attestation for the current revision gets its original receipt again.
    pub async fn submit(&self, signed: &Signed, now: DateTime<Utc>) -> Result<Receipt, Refusal> {
        let evidence = self.verified(signed)?;
        let issued = self
            .find(evidence.challenge)
            .await
            .ok_or(Refusal::Replayed)?;
        let facts = complete(&evidence, issued.mode == "tunnel")?;
        if issued.revision != evidence.revision {
            return Err(Refusal::Replayed);
        }
        if issued.revision != issued.current {
            return Err(Refusal::Superseded);
        }
        let digest = hex(&Sha256::digest(&signed.body));
        if let Some((earlier, receipt)) = self.accepted(issued.id).await {
            return if earlier == digest {
                Ok(receipt)
            } else {
                Err(Refusal::Replayed)
            };
        }
        let window = Window {
            issued_at: issued.issued_at,
            expires_at: issued.expires_at,
        };
        fresh(window, evidence.observed_at, now)?;
        if issued.requester_id.is_none() {
            return Err(Refusal::RequesterUnavailable);
        }
        if facts.credential != bind(issued.id, &issued.secret) {
            return Err(Refusal::CredentialMismatch);
        }
        bound(&facts, issued.zone.as_deref())?;
        lifetime(&facts, now)?;
        scope(&facts)?;
        let accepted = Accepted {
            digest: &digest,
            verifier: &signed.key,
            observed_at: evidence.observed_at,
            now,
        };
        Ok(self.record(&issued, accepted).await)
    }

    /// Each receipt of the connection with its revision, and whether that revision is current.
    pub async fn receipts(&self, connection: Uuid) -> Vec<(Receipt, bool)> {
        let rows: Vec<(Uuid, i32, bool)> = sqlx::query_as(
            "select id, revision, revision = (select max(revision) from h184.credentials where connection_id = $1)
             from h184.receipts where connection_id = $1 order by accepted_at, revision",
        )
        .bind(connection)
        .fetch_all(self.pool)
        .await
        .unwrap();
        rows.into_iter()
            .map(|(id, revision, current)| (Receipt { id, revision }, current))
            .collect()
    }

    fn verified(&self, signed: &Signed) -> Result<Attestation, Refusal> {
        let (_, public) = self
            .trusted
            .iter()
            .find(|(id, _)| *id == signed.key)
            .ok_or(Refusal::UntrustedVerifier)?;
        UnparsedPublicKey::new(&ED25519, public)
            .verify(&signed.body, &signed.signature)
            .map_err(|_| Refusal::UntrustedVerifier)?;
        serde_json::from_slice(&signed.body).map_err(|_| Refusal::Unreadable)
    }

    async fn find(&self, challenge: Uuid) -> Option<Challenge> {
        sqlx::query_as(
            "select c.id, c.connection_id, c.revision, k.mode, c.requester_id, c.issued_at, c.expires_at,
                    k.secret, r.zone,
                    (select max(revision) from h184.credentials where connection_id = c.connection_id) as current
             from h184.challenges c
             join h184.credentials k on k.connection_id = c.connection_id and k.revision = c.revision
             join hosting_domains.requests r on r.id = c.connection_id
             where c.id = $1",
        )
        .bind(challenge)
        .fetch_optional(self.pool)
        .await
        .unwrap()
    }

    async fn accepted(&self, challenge: Uuid) -> Option<(String, Receipt)> {
        let row: Option<(String, Uuid, i32)> = sqlx::query_as(
            "select digest, id, revision from h184.receipts where challenge_id = $1",
        )
        .bind(challenge)
        .fetch_optional(self.pool)
        .await
        .unwrap();
        row.map(|(digest, id, revision)| (digest, Receipt { id, revision }))
    }

    async fn record(&self, issued: &Challenge, accepted: Accepted<'_>) -> Receipt {
        let id = Uuid::new_v4();
        sqlx::query(
            "insert into h184.receipts (id, challenge_id, connection_id, revision, digest, verifier, observed_at, accepted_at)
             values ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(id)
        .bind(issued.id)
        .bind(issued.connection_id)
        .bind(issued.revision)
        .bind(accepted.digest)
        .bind(accepted.verifier)
        .bind(accepted.observed_at)
        .bind(accepted.now)
        .execute(self.pool)
        .await
        .unwrap();
        Receipt {
            id,
            revision: issued.revision,
        }
    }
}
