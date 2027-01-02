//! The calls of a hosted hub (HMD-037, R-129); the cloud never sees a device's token.
//! No call here writes an invite, claim, token, cloud key or hub address to a log or an entry (LOG-007, LNK-008).

use std::{path::Path, sync::Arc};

use async_graphql::{Context, Object, Result, SimpleObject};
use axum::http::header::SET_COOKIE;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq as _;

use super::{
    super::claims::{CLAIM_BYTES, ClaimHash, Claims, ComputerClaims, OpenClaim},
    HubAddress, ListedDevice, MadeInvite, NAME_CHARS, NAME_RULE, Request,
    change::Record,
    computer::{self, ComputerInstall},
    control_of,
    desk::Desk,
    to_graphql,
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    config::{Config, LINK_DEVICES},
    fleet::{
        access::{self, AuthPayload, BrowserTickets, Identity, SameOrigin, TICKET_BYTES},
        events::{self, ActorKind, Bus, ClientAddr, NewEvent, Operator, Severity, Source},
    },
};

const NOT_HOSTED: &str = "This hub is not hosted by Anima.ing.";
const WRONG_KEY: &str = "The cloud key is wrong.";
/// How long the claim of a device that is already on the link works: as long as an invite.
pub(super) const CLAIM_LIFE: chrono::TimeDelta = chrono::TimeDelta::minutes(15);
const WRONG_TICKET: &str = "The ticket is used, expired or wrong.";
const TOO_MANY_TICKETS: &str = "Too many browser tickets are open. Try again in a minute.";
const WRONG_CLAIM: &str =
    "The claim is used, expired or wrong, or this device did not join with its invite.";

/// K1 `HostedDeviceInvite`: shown once to the cloud, which passes it to the device. No `Debug`.
#[derive(SimpleObject)]
pub struct HostedDeviceInvite {
    /// The link invite: works once and expires (LNK-003). Null when a device with this name is
    /// already on the link: the claim then gives that device a new token.
    invite: Option<String>,
    /// The one-time claim that the device that joined with `invite` trades for its token.
    claim: String,
    expires_at: DateTime<Utc>,
}

/// K1 `HostedBrowserTicket`: shown once to the cloud. No `Debug`.
#[derive(SimpleObject)]
pub struct HostedBrowserTicket {
    /// The one-time ticket that the gateway trades for the session cookie of the hub.
    ticket: String,
    expires_at: DateTime<Utc>,
}

/// K1 `HostedBrowserSignIn`: the token is only in the cookie of the answer, never in its body.
#[derive(SimpleObject)]
pub struct HostedBrowserSignIn {
    /// When the session ends at the latest; it ends sooner after 30 minutes with no
    /// use: a page that asks by itself and an open socket are no use (K7 `Anima-Attended`).
    expires_at: DateTime<Utc>,
}

#[derive(Default)]
pub struct HostedMutation;

#[Object]
impl HostedMutation {
    async fn hosted_command_line_claim(
        &self,
        ctx: &Context<'_>,
        cloud_key: String,
        computer: String,
    ) -> Result<HostedDeviceInvite> {
        let claims = &schema_dependency::<super::super::claims::CommandLineClaims>(ctx)?.0;
        make_invite(ctx, cloud_key, computer, claims).await
    }

    /// An invite and a one-time claim for the computer named `name`, which has no application, for
    /// the Anima.ing cloud only: the person approved the computer at the account site. The claim
    /// gives a daemon enrolment code (`claimComputerEnrolment`) and never a token of the operator
    /// (HM-T70). Needs no token.
    async fn hosted_computer_install(
        &self,
        ctx: &Context<'_>,
        cloud_key: String,
        name: String,
    ) -> Result<ComputerInstall> {
        let config = schema_dependency::<Arc<Config>>(ctx)?;
        check_cloud_key(&cloud_key_file(ctx)?, &cloud_key).await?;
        let by = Record {
            pool: pool(ctx)?.clone(),
            bus: schema_dependency::<Bus>(ctx)?.clone(),
            who: (Operator::hub(), *schema_dependency::<ClientAddr>(ctx)?),
            now: schema_dependency::<Arc<dyn Clock>>(ctx)?.now(),
        };
        let claims = schema_dependency::<ComputerClaims>(ctx)?.clone();
        let desk = Desk::new(config.link_control.clone(), claims, by)?;
        computer::install(ctx, &desk, &name).await
    }

    async fn claim_command_line_token(
        &self,
        ctx: &Context<'_>,
        claim: String,
    ) -> Result<access::RemoteAuthPayload> {
        let claims = &schema_dependency::<super::super::claims::CommandLineClaims>(ctx)?.0;
        let sender = take_claim(ctx, &claim, claims).await?;
        ctx.insert_http_header("cache-control", "no-store");
        let device = access::HostedDevice {
            client: *schema_dependency::<ClientAddr>(ctx)?,
            name: &sender.name,
            at: schema_dependency::<Arc<dyn Clock>>(ctx)?.now(),
        };
        access::sign_in_remote(pool(ctx)?, device).await
    }

    /// An invite and a claim for the device named `name`, for the Anima.ing cloud only: it
    /// sends the key of `ANIMA_HOSTED_CLOUD_KEY_FILE`. A device already on the link gets a claim
    /// only. A new claim for a name ends the open claim of that name. Needs no token (R-129).
    async fn hosted_device_invite(
        &self,
        ctx: &Context<'_>,
        cloud_key: String,
        name: String,
    ) -> Result<HostedDeviceInvite> {
        make_invite(ctx, cloud_key, name, schema_dependency::<Claims>(ctx)?).await
    }

    /// Where this hub is now, for the Anima.ing cloud only: it sends the key of
    /// `ANIMA_HOSTED_CLOUD_KEY_FILE` and gives the address to a device that is on the link
    /// already, so that a device that missed a move finds the hub (HMD-082). The address holds
    /// the pre-shared key of the link: nothing is written. Needs no token.
    async fn hosted_link_address(&self, ctx: &Context<'_>, cloud_key: String) -> Result<String> {
        check_cloud_key(&cloud_key_file(ctx)?, &cloud_key).await?;
        let address: HubAddress = (control_of(ctx)?.call(Request::AddressShow).await)
            .map_err(|error| to_graphql(&error, None))?;
        ctx.insert_http_header("cache-control", "no-store");
        Ok(address.expose().to_owned())
    }

    /// A one-time ticket for a browser of the account, for the Anima.ing cloud only: it sends
    /// the key of `ANIMA_HOSTED_CLOUD_KEY_FILE`. The gateway trades the ticket at once with
    /// `hostedBrowserSignIn`. Needs no token (HMD-061).
    async fn hosted_browser_ticket(
        &self,
        ctx: &Context<'_>,
        cloud_key: String,
    ) -> Result<HostedBrowserTicket> {
        check_cloud_key(&cloud_key_file(ctx)?, &cloud_key).await?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let ticket =
            URL_SAFE_NO_PAD.encode(access::random_bytes::<TICKET_BYTES>().map_err(internal)?);
        let expires_at = schema_dependency::<BrowserTickets>(ctx)?
            .open(&ticket, now)
            .ok_or_else(|| coded(TOO_MANY_TICKETS, ErrorCode::Unavailable))?;
        ctx.insert_http_header("cache-control", "no-store");
        Ok(HostedBrowserTicket { ticket, expires_at })
    }

    /// The session cookie of this hub for the browser that the gateway serves, in trade for
    /// `ticket`. The gateway sends it from the public origin and gives the `Set-Cookie` of the
    /// answer to the browser; the ticket is never in an address and never in the browser. The
    /// ticket works once. A session whose cookie the request carries ends, since the new cookie
    /// replaces it. Needs no token (HMD-061, HMD-062).
    async fn hosted_browser_sign_in(
        &self,
        ctx: &Context<'_>,
        ticket: String,
    ) -> Result<HostedBrowserSignIn> {
        cloud_key_file(ctx)?;
        if ctx.data_opt::<SameOrigin>().is_none() {
            return Err(access::other_origin());
        }
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        if !schema_dependency::<BrowserTickets>(ctx)?.use_ticket(&ticket, now) {
            return Err(coded(WRONG_TICKET, ErrorCode::Unauthenticated));
        }
        let client = *schema_dependency::<ClientAddr>(ctx)?;
        let (db, bus) = (pool(ctx)?, schema_dependency::<Bus>(ctx)?);
        let browser = access::HostedBrowser {
            client,
            at: now,
            ticket: &ticket,
            had: ctx.data_opt::<Identity>(),
        };
        let session = browser.sign_in(db, bus).await?;
        ctx.insert_http_header("cache-control", "no-store");
        ctx.append_http_header(SET_COOKIE, session.set_cookie);
        Ok(HostedBrowserSignIn {
            expires_at: session.expires_at,
        })
    }

    /// Ends the session that `hostedBrowserSignIn` gave for `ticket`, for the gateway: it sends
    /// this from the public origin when its own session ends. The spent ticket can do only this.
    /// True when the session was there; false when it had ended, or for a ticket that gave none.
    /// Needs no token (HMD-062).
    async fn end_hosted_browser_session(&self, ctx: &Context<'_>, ticket: String) -> Result<bool> {
        cloud_key_file(ctx)?;
        if ctx.data_opt::<SameOrigin>().is_none() {
            return Err(access::other_origin());
        }
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let client = *schema_dependency::<ClientAddr>(ctx)?;
        ctx.insert_http_header("cache-control", "no-store");
        access::BrowserSession::end(pool(ctx)?, client, now, &ticket).await
    }

    /// The token of the device that sends this, when it joined the link with the invite of
    /// `claim`. The claim works once. Needs no token (R-129).
    async fn claim_device_token(&self, ctx: &Context<'_>, claim: String) -> Result<AuthPayload> {
        let sender = take_claim(ctx, &claim, schema_dependency::<Claims>(ctx)?).await?;
        let client = *schema_dependency::<ClientAddr>(ctx)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let (db, bus) = (pool(ctx)?, schema_dependency::<Bus>(ctx)?);
        ctx.insert_http_header("cache-control", "no-store");
        let device = access::HostedDevice {
            client,
            name: &sender.name,
            at: now,
        };
        access::sign_in_hosted(db, bus, device).await
    }
}

/// The cloud key file of this hub; `FORBIDDEN` on a hub that is not hosted.
fn cloud_key_file(ctx: &Context<'_>) -> Result<std::path::PathBuf> {
    (schema_dependency::<Arc<Config>>(ctx)?
        .hosted_cloud_key_file
        .clone())
    .ok_or_else(|| coded(NOT_HOSTED, ErrorCode::Forbidden))
}

/// Compares the hashes of the sent key and of the file's key in constant time. A file that
/// cannot be read is the hub's fault; an empty key never matches.
async fn check_cloud_key(file: &Path, sent: &str) -> Result<()> {
    let kept = tokio::fs::read_to_string(file).await.map_err(internal)?;
    let kept = kept.trim();
    let matches = !kept.is_empty()
        && bool::from(Sha256::digest(kept.as_bytes()).ct_eq(&Sha256::digest(sent.as_bytes())));
    if matches {
        Ok(())
    } else {
        Err(coded(WRONG_KEY, ErrorCode::Unauthenticated))
    }
}

async fn make_invite(
    ctx: &Context<'_>,
    cloud_key: String,
    name: String,
    claims: &Claims,
) -> Result<HostedDeviceInvite> {
    check_cloud_key(&cloud_key_file(ctx)?, &cloud_key).await?;
    let length = name.chars().count();
    if length == 0 || length > NAME_CHARS || name.chars().any(char::is_control) {
        return Err(invalid(&[FieldError::new("name", NAME_RULE)]));
    }
    let control = control_of(ctx)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let devices: Vec<ListedDevice> =
        (control.call(Request::DevicesList).await).map_err(|error| to_graphql(&error, None))?;
    ctx.insert_http_header("cache-control", "no-store");
    let (invite, expires, message) = if devices.iter().any(|device| device.name == name) {
        let message = format!("The Anima.ing cloud asked a new token for the device {name}.");
        (None, now + CLAIM_LIFE, message)
    } else {
        let made: MadeInvite = (control
            .call(Request::InvitesMake {
                name: &name,
                minutes: None,
            })
            .await)
            .map_err(|error| to_graphql(&error, Some("name")))?;
        let message = format!("The Anima.ing cloud made a link invite for the device {name}.");
        (Some(made.invite.expose().to_owned()), made.expires, message)
    };
    let claim = URL_SAFE_NO_PAD.encode(access::random_bytes::<CLAIM_BYTES>().map_err(internal)?);
    let open = OpenClaim {
        device_name: name,
        expires,
    };
    claims.open(ClaimHash::of(&claim), open, now);
    let event = NewEvent {
        severity: Severity::Info,
        source: Source::Access,
        device: None,
        message,
        actor: ActorKind::Hub,
    };
    let mut conn = pool(ctx)?.acquire().await.map_err(internal)?;
    let bus = schema_dependency::<Bus>(ctx)?;
    events::record(&mut conn, bus, now, event)
        .await
        .map_err(internal)?;
    Ok(HostedDeviceInvite {
        invite,
        claim,
        expires_at: expires,
    })
}

async fn take_claim(ctx: &Context<'_>, claim: &str, claims: &Claims) -> Result<ListedDevice> {
    cloud_key_file(ctx)?;
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    let refused = || coded(WRONG_CLAIM, ErrorCode::Unauthenticated);
    let from_link = matches!(client.0.to_canonical(), std::net::IpAddr::V6(address) if LINK_DEVICES.contains(&address));
    if !from_link {
        return Err(refused());
    }
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let devices: Vec<ListedDevice> = (control_of(ctx)?.call(Request::DevicesList).await)
        .map_err(|error| to_graphql(&error, None))?;
    let sender = devices
        .into_iter()
        .find(|device| device.address == client.0);
    // The claim is spent before the device is compared, so a wrong sender cannot try it twice.
    let open = claims
        .use_claim(ClaimHash::of(claim), now)
        .ok_or_else(refused)?;
    let sender = sender
        .filter(|device| device.name == open.device_name)
        .ok_or_else(refused)?;
    Ok(sender)
}
