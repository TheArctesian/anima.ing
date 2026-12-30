//! The sign-in of a device of a hosted hub (hosted-mode.md HMD-037, R-129). The Anima.ing account
//! is the only way in: the link domain checks the device and its claim, then this file gives the
//! device a login token of the hub's one operator. The operator has a password that no one
//! knows, and a hosted hub refuses every password sign-in (`Error::Hosted`).

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    super::{
        ClientAddr, Error, Identity, Operator,
        actor::{self, Declaration, Signals},
        browser,
        graphql::AuthPayload,
        hash_password,
        password::Password,
        store::{self, NewToken},
        tokens::{
            HOSTED_BROWSER_IDLE, HOSTED_BROWSER_LIFETIME, LOGIN_LIFETIME, Scope, TOKEN_BYTES,
            Token, TokenKind,
        },
    },
    SignedIn, audit_entry,
    browser_ticket::TicketHash,
    command_line, random,
    sign_out::{Replaced, retire},
};
use crate::{
    fleet::events::{self, AuditAction, AuditTarget, Bus, NewAudit, NewEvent, Severity, Source},
    ids::OperatorId,
};

/// The device that signs in: where its request came from, its name on the link, and when.
pub struct HostedDevice<'a> {
    pub client: ClientAddr,
    pub name: &'a str,
    pub at: DateTime<Utc>,
}

/// Gives the device a login token for 30 days (D-7), with its audit entry and event
/// in one transaction. The caller has checked that the device joined the link with the invite
/// of a claim, and has used that claim.
///
/// # Errors
///
/// `INTERNAL` (K7) when the token cannot be made or kept; the process log gets the fault.
pub async fn sign_in_hosted(
    db: &PgPool,
    bus: &Bus,
    device: HostedDevice<'_>,
) -> async_graphql::Result<AuthPayload> {
    let entry = Entry {
        client: device.client,
        at: device.at,
        token: TokenKind::Login,
        way: Way::Device(device.name),
        change: serde_json::json!({ "device": device.name, "through": "account" }),
        message: format!(
            "The device {} signed in with the Anima.ing account.",
            device.name
        ),
    };
    issue(db, bus, entry)
        .await
        .map(AuthPayload)
        .map_err(Error::into_graphql)
}

/// The browser that the gateway signs in: where its request came from, when, the one-time ticket
/// that the caller has used, and the session that the browser had, from its cookie.
pub struct HostedBrowser<'a> {
    pub client: ClientAddr,
    pub at: DateTime<Utc>,
    pub ticket: &'a str,
    pub had: Option<&'a Identity>,
}

impl HostedBrowser<'_> {
    /// Gives the browser the session of a hosted hub (HMD-061, HMD-062): a browser token for at most
    /// 12 hours that ends after 30 minutes with no use, with its audit entry and event in one
    /// transaction. The session that the browser had ends in it too: the new cookie overwrites that
    /// one, and nothing else could end it (SEC-002).
    ///
    /// # Errors
    ///
    /// `INTERNAL` (K7) when the token cannot be made or kept; the process log gets the fault.
    pub async fn sign_in(self, db: &PgPool, bus: &Bus) -> async_graphql::Result<BrowserSession> {
        let entry = Entry {
            client: self.client,
            at: self.at,
            token: TokenKind::Browser,
            way: Way::Browser {
                ticket: TicketHash::of(self.ticket),
                had: Replaced::of(self.had),
            },
            change: serde_json::json!({ "browser": true, "through": "account" }),
            message: "A browser signed in with the Anima.ing account.".to_owned(),
        };
        let signed_in = issue(db, bus, entry).await.map_err(Error::into_graphql)?;
        Ok(BrowserSession {
            set_cookie: browser::signed_in_for(&signed_in.token, HOSTED_BROWSER_LIFETIME),
            expires_at: signed_in.expires_at,
        })
    }
}

/// The browser session of a hosted hub, as the answer carries it: the `Set-Cookie` value, which
/// holds the token and is marked sensitive (LOG-007), and when the session ends at the latest.
pub struct BrowserSession {
    pub set_cookie: axum::http::HeaderValue,
    pub expires_at: DateTime<Utc>,
}

impl BrowserSession {
    /// Ends the browser session that was given for `ticket`, with its audit entry in one transaction
    /// (HMD-062, SF-236). `false` when that session is over, or when `ticket` never gave one. The
    /// ticket is the right to do it: only the gateway that traded it holds it, and it opens nothing.
    ///
    /// # Errors
    ///
    /// `INTERNAL` (K7) when the token cannot be deleted; the process log gets the fault.
    pub async fn end(
        db: &PgPool,
        client: ClientAddr,
        at: DateTime<Utc>,
        ticket: &str,
    ) -> async_graphql::Result<bool> {
        let end = async {
            let mut tx = db.begin().await?;
            let ended = store::delete_token_of_ticket(&mut tx, TicketHash::of(ticket)).await?;
            let Some((id, name)) = ended else {
                return Ok(false);
            };
            let operator = operator_of(id, name, TokenKind::Browser);
            let entry = audit_entry(operator, AuditAction::Logout, client);
            events::audit(&mut tx, at, entry).await?;
            tx.commit().await?;
            Ok(true)
        };
        end.await.map_err(Error::into_graphql)
    }
}

/// Who comes in by the account.
enum Way<'a> {
    /// The device with this name on the link.
    Device(&'a str),
    /// A browser of the gateway: the ticket it was let in for, and the session it had.
    Browser {
        ticket: TicketHash,
        had: Option<Replaced>,
    },
}

/// One way in by the account: who asks, when, which token it gets, and what the trail says.
struct Entry<'a> {
    client: ClientAddr,
    at: DateTime<Utc>,
    token: TokenKind,
    way: Way<'a>,
    change: serde_json::Value,
    message: String,
}

/// How long the token of a way in lasts, and its longest time with no request: a device has
/// 30 days (D-7) and no such rule; a browser has 12 hours and 30 minutes (HMD-062).
fn terms(kind: TokenKind) -> (chrono::TimeDelta, Option<chrono::TimeDelta>) {
    if kind == TokenKind::Browser {
        (HOSTED_BROWSER_LIFETIME, Some(HOSTED_BROWSER_IDLE))
    } else {
        (LOGIN_LIFETIME, None)
    }
}

/// The operator of the hub as a request with a token of `kind` and no declaration acts.
fn operator_of(id: OperatorId, name: String, kind: TokenKind) -> Operator {
    let signals = Signals {
        token: kind,
        made_for: None,
        declared: Declaration::default(),
    };
    Operator {
        id,
        name,
        actor: actor::actor(signals, None),
    }
}

/// Ends what the new token `(id, expires_at)` replaces. A device's new sign-in replaces its
/// earlier ones and keeps their command-line token (R-383, SGN-NEW-linked); a browser's replaces
/// the session it had, and keeps its ticket with the new one (HMD-062).
async fn replace(
    tx: &mut PgConnection,
    way: Way<'_>,
    new: (Uuid, DateTime<Utc>),
    change: &command_line::Change<'_>,
) -> Result<(), Error> {
    match way {
        Way::Device(name) => command_line::renew(tx, name, new, change).await,
        Way::Browser { ticket, had } => {
            store::keep_browser_ticket(tx, new.0, ticket).await?;
            if let Some(mut had) = had {
                // This sign-in deletes the old token, so its sign-out is this request's (LOG-014).
                had.operator.actor = change.operator.actor.clone();
                retire(tx, had, change.client, change.at).await?;
            }
            Ok(())
        }
    }
}

/// Gives the token of `entry`, and ends what it replaces in the same transaction.
async fn issue(db: &PgPool, bus: &Bus, entry: Entry<'_>) -> Result<SignedIn, Error> {
    let Entry {
        client,
        at: now,
        token: kind,
        way,
        change,
        message,
    } = entry;
    // A password of 256 random bits, kept by no one: the operator row needs a hash.
    let unknown = Password::new(URL_SAFE_NO_PAD.encode(random::<32>()?));
    let password_hash = hash_password(unknown).await?;
    let token = Token::from_random(random::<TOKEN_BYTES>()?);
    let (lifetime, idle) = terms(kind);
    let expires_at = now + lifetime;
    let mut tx = db.begin().await?;
    let account = store::hosted_operator(&mut tx, &password_hash, now).await?;
    let new_token = NewToken {
        operator: account.id,
        hash: token.hash(),
        kind,
        scope: Scope::Write,
        expires_at,
    };
    let id = store::insert_token_with_idle(&mut tx, &new_token, now, idle).await?;
    let operator = operator_of(account.id, account.username.clone(), kind);
    let by = command_line::Change {
        operator: &operator,
        client,
        at: now,
    };
    replace(&mut tx, way, (id, expires_at), &by).await?;
    let actor = operator.actor.kind();
    let audit = NewAudit {
        target: AuditTarget::Operator(operator.id),
        operator,
        action: AuditAction::Login,
        client,
        change,
    };
    events::audit(&mut tx, now, audit).await?;
    let event = NewEvent {
        severity: Severity::Info,
        source: Source::Access,
        device: None,
        message,
        actor,
    };
    events::record(&mut tx, bus, now, event).await?;
    tx.commit().await?;
    Ok(SignedIn {
        token,
        expires_at,
        account,
    })
}
