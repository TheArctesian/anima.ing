//! The link GraphQL part (K1; FRN-009, LNK-003, LNK-004, OR-S6-3).
//! Link changes require a signed-in operator, checked before dispatch and by the resolver (D-23).
//! Each successful change writes an audit entry and event without the invite or public key.

mod android;
mod change;
mod computer;
mod desk;
mod hosted;
mod relay;

use change::Change;
pub(crate) use change::Record;
pub use computer::{ComputerInstall, ComputerMutation};
pub(crate) use desk::{Admission, Desk};
pub use hosted::{HostedDeviceInvite, HostedMutation};
pub use relay::RelayQuery;

use std::sync::Arc;

use async_graphql::{Context, Error as GraphQlError, Object, Result};
use chrono::{DateTime, Utc};

use super::{
    Error, LinkPath, Refusal,
    model::{HubAddress, ListedDevice, MadeInvite, Revoked},
    socket::Control,
    wire::Request,
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, schema_dependency},
    config::Config,
    fleet::access::{Authenticated, operator_only},
    scalars::IpAddr,
    text::clean,
};

/// The longest device name the link takes (`link/devices/list.go`).
const NAME_CHARS: usize = 64;
/// A fingerprint is 8 hex digits (`tunnel.DeviceKey.Fingerprint`); the cap leaves room.
const FINGERPRINT_CHARS: usize = 16;
/// A relay is named by a host name, at most 253 characters.
const RELAY_CHARS: usize = 253;
/// Longer than any key text the link writes; a longer argument is not sent.
const KEY_CHARS: usize = 256;

/// A device the link permits (LNK-004).
pub struct LinkDevice(ListedDevice);

#[Object]
impl LinkDevice {
    /// The device's public key, as `revokeLinkDevice` takes it.
    async fn key(&self) -> &str {
        &self.0.key
    }

    /// The short form of the key that `anima-link join` prints on the device.
    async fn fingerprint(&self) -> String {
        clean(&self.0.fingerprint, FINGERPRINT_CHARS)
    }

    async fn name(&self) -> String {
        clean(&self.0.name, NAME_CHARS)
    }

    /// The device's link address: the client address the hub records for it.
    async fn address(&self) -> IpAddr {
        IpAddr(self.0.address)
    }

    async fn path(&self) -> LinkPath {
        self.0.path
    }

    /// The name of the relay's region when the path is `RELAYED`, from the relay map of the hub;
    /// its code when the map gives no name (TRL-002).
    async fn relay(&self) -> Option<String> {
        (self.0.relay.as_deref()).map(|relay| clean(relay, RELAY_CHARS))
    }

    /// When the device's key stops being permitted; null when the link gives no time.
    async fn expires_at(&self) -> Option<DateTime<Utc>> {
        (self.0.expires > DateTime::UNIX_EPOCH).then_some(self.0.expires)
    }

    /// Last authenticated presence heartbeat.
    async fn last_present(&self) -> Option<DateTime<Utc>> {
        self.0.seen
    }

    /// The streams open now.
    async fn streams(&self) -> i32 {
        saturated(self.0.streams)
    }

    /// The bytes from the hub to the device since the hub link started (LNK-019); null for an
    /// older link.
    async fn sent_bytes(&self) -> Option<f64> {
        self.0.sent.map(byte_count)
    }

    /// The bytes from the device to the hub since the hub link started (LNK-019); null for an
    /// older link.
    async fn received_bytes(&self) -> Option<f64> {
        self.0.received.map(byte_count)
    }

    /// The last handshake of the tunnel with the device; null when there was none.
    async fn last_handshake(&self) -> Option<DateTime<Utc>> {
        self.0.handshake
    }
}

/// A count of bytes as a K1 `Float`: exact up to 2^53 bytes.
#[expect(
    clippy::cast_precision_loss,
    reason = "a count of bytes is exact as an f64 up to 2^53 bytes (8 PiB)"
)]
fn byte_count(bytes: u64) -> f64 {
    bytes as f64
}

/// K1 `LinkInvite`. No `Debug` of the invite: `MadeInvite` prints none.
pub struct LinkInvite(MadeInvite);

#[Object]
impl LinkInvite {
    /// Shown once; it works once and expires (LNK-003). The hub keeps no copy.
    async fn invite(&self) -> &str {
        self.0.invite.expose()
    }

    async fn expires_at(&self) -> DateTime<Utc> {
        self.0.expires
    }
}

#[derive(Default)]
pub struct Query;

#[Object(name = "LinkQuery")]
impl Query {
    /// The devices the link permits, in the link's order.
    #[graphql(guard = "Authenticated")]
    async fn link_devices(&self, ctx: &Context<'_>) -> Result<Vec<LinkDevice>> {
        let devices: Vec<ListedDevice> = control_of(ctx)?
            .call(Request::DevicesList)
            .await
            .map_err(|error| to_graphql(&error, None))?;
        Ok(devices.into_iter().map(LinkDevice).collect())
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "LinkMutation")]
impl Mutation {
    /// A short-lived private connection offer for one enrolled caller.
    #[graphql(guard = "Authenticated")]
    async fn open_internet_exit(
        &self,
        ctx: &Context<'_>,
        target: String,
        caller: String,
    ) -> Result<String> {
        operator_only(ctx, "openInternetExit")?;
        ctx.insert_http_header("Cache-Control", "no-store");
        if target == caller
            || [&target, &caller]
                .iter()
                .any(|key| key.len() != 72 || !key.starts_with("nodekey:"))
        {
            return Err(invalid(&[FieldError::new("target", KEY_RULE)]));
        }
        let control = control_of(ctx)?;
        let devices: Vec<ListedDevice> = control
            .call(Request::DevicesList)
            .await
            .map_err(|error| to_graphql(&error, None))?;
        let enrolled = |key: &str| {
            devices
                .iter()
                .find(|item| item.key == key)
                .map(|item| clean(&item.name, NAME_CHARS))
                .ok_or_else(|| to_graphql(&Error::Refused(Refusal::DeviceUnknown), None))
        };
        let source = enrolled(&caller)?;
        let destination = enrolled(&target)?;
        change::run(
            ctx,
            Change {
                call: async move {
                    control
                        .call::<String>(Request::ExitOpen {
                            target: &target,
                            caller: &caller,
                        })
                        .await
                },
                field: None,
                entry_of: move |_: &String| change::exit_requested(&source, &destination),
                unwritten: |_: String| {
                    std::future::ready(
                        "The hub could not record the exit request. The unused offer will expire.",
                    )
                },
            },
        )
        .await
    }

    /// Manage only the fixed recipes on an opted-in Android phone.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "Keep the existing K1 key and action arguments compatible when adding optional job input"
    )]
    async fn android_applications(
        &self,
        ctx: &Context<'_>,
        key: String,
        action: String,
        job: Option<android::AlpineJobInput>,
    ) -> Result<android::AndroidAppState> {
        operator_only(ctx, "androidApplications")?;
        android::apps(ctx, key, action, job).await
    }

    /// An invite for a new device. An empty `name` lets the device supply its own. Login or browser token only (D-23).
    #[graphql(guard = "Authenticated")]
    async fn create_link_invite(&self, ctx: &Context<'_>, name: String) -> Result<LinkInvite> {
        operator_only(ctx, "createLinkInvite")?;
        let control = control_of(ctx)?;
        let length = name.chars().count();
        if length > NAME_CHARS || name.chars().any(char::is_control) {
            return Err(invalid(&[FieldError::new(
                "name",
                "Use up to 64 visible characters, or leave the name empty.",
            )]));
        }
        // The answer holds a secret: no cache may keep it.
        ctx.insert_http_header("cache-control", "no-store");
        let (asked, entry_name, undo_name) = (control.clone(), name.clone(), name.clone());
        let made = change::run(
            ctx,
            Change {
                call: async move {
                    let request = Request::InvitesMake {
                        name: &name,
                        minutes: None,
                    };
                    asked.call::<MadeInvite>(request).await
                },
                field: Some("name"),
                entry_of: move |made: &MadeInvite| change::invite_made(&entry_name, made),
                unwritten: move |made: MadeInvite| async move {
                    change::withdrawn(&control, &undo_name, made.expires).await
                },
            },
        )
        .await?;
        Ok(LinkInvite(made))
    }

    /// Removes the device with this key from the link and closes its streams; returns how many
    /// it closed. Login or browser token only (D-23).
    #[graphql(guard = "Authenticated")]
    async fn revoke_link_device(&self, ctx: &Context<'_>, key: String) -> Result<i32> {
        operator_only(ctx, "revokeLinkDevice")?;
        let control = control_of(ctx)?;
        if key.is_empty() || key.chars().count() > KEY_CHARS {
            return Err(invalid(&[FieldError::new("key", KEY_RULE)]));
        }
        let devices: Vec<ListedDevice> =
            (control.call(Request::DevicesList).await).map_err(|error| to_graphql(&error, None))?;
        let device = (devices.into_iter())
            .find(|device| device.key == key)
            .ok_or_else(|| to_graphql(&Error::Refused(Refusal::DeviceUnknown), None))?;
        let revoked = change::run(
            ctx,
            Change {
                call: async move {
                    let request = Request::DevicesRevoke { key: &key };
                    control.call::<Revoked>(request).await
                },
                field: Some("key"),
                entry_of: move |revoked: &Revoked| change::device_revoked(&device, revoked),
                unwritten: |_: Revoked| std::future::ready(change::REVOKED_UNAUDITED),
            },
        )
        .await?;
        Ok(saturated(revoked.streams_closed))
    }
}

const NAME_RULE: &str = "A device needs a name of 1 to 64 visible characters.";
const KEY_RULE: &str = "That is not the key of a device on the link (see linkDevices).";
const LINK_OFF: &str = "This hub has no device link (ANIMA_LINK_CONTROL is not set).";
const NO_ANSWER: &str = "The device link (anima-link) did not answer. Check that it runs.";
const EXPOSED: &str = "The hub does not use the link's control socket: another user owns it \
                       or can reach it. See the hub's log.";
const UNKNOWN: &str = "No device on the link has this key.";
const RELAY_KEYS: &str =
    "The relay did not take the key of the invite, so no invite was made. Try again later.";

/// The link's control socket; `UNAVAILABLE` when the hub has none.
fn control_of(ctx: &Context<'_>) -> Result<Control> {
    let config = schema_dependency::<Arc<Config>>(ctx)?;
    (config.link_control.clone())
        .map(Control::of_hub)
        .ok_or_else(|| to_graphql(&Error::Off, None))
}

/// The K7 error of a failed link call. A refusal about the input is `VALIDATION` on `field`;
/// with no input field it is the hub's own mistake, so `INTERNAL`. The process log gets the
/// fault word and, for an exposed socket, the rule it breaks; never a reply (LOG-007).
fn to_graphql(error: &Error, field: Option<&'static str>) -> GraphQlError {
    match (error, field) {
        (Error::Refused(_), Some("android")) => coded(
            "Check the device connection, remote deployment permission and current application state before retrying.",
            ErrorCode::Unavailable,
        ),
        (Error::Off, _) => coded(LINK_OFF, ErrorCode::Unavailable),
        (
            Error::Exposed(_)
            | Error::NotRunning
            | Error::TimedOut
            | Error::Connection
            | Error::Unreadable,
            _,
        ) => unavailable(error),
        (Error::Refused(Refusal::DeviceUnknown), _) => coded(UNKNOWN, ErrorCode::NotFound),
        (Error::Refused(Refusal::RelayKeys), _) => coded(RELAY_KEYS, ErrorCode::Unavailable),
        (Error::Refused(Refusal::BadName | Refusal::BadRequest), Some(field)) => {
            let rule = if field == "name" { NAME_RULE } else { KEY_RULE };
            invalid(&[FieldError::new(field, rule)])
        }
        (Error::Refused(refusal), _) => internal(Error::Refused(*refusal)),
    }
}

/// `UNAVAILABLE` for a link the hub cannot use, with the fault word in the process log and,
/// for an exposed socket, the rule it breaks.
fn unavailable(error: &Error) -> GraphQlError {
    let (rule, message) = match error {
        Error::Exposed(rule) => (*rule, EXPOSED),
        _ => ("", NO_ANSWER),
    };
    tracing::warn!(fault = error.fault(), rule, "link control call failed");
    coded(message, ErrorCode::Unavailable)
}

/// A count of the link as a GraphQL `Int`.
fn saturated(count: i64) -> i32 {
    i32::try_from(count.max(0)).unwrap_or(i32::MAX)
}
