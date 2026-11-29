//! Screen sharing on Linux with a VNC password that the device's daemon sets (LVS-001, LVS-005,
//! LVS-006; K8 Section 11, R-NEW-lvs): the setup request of a device, and how a daemon's report
//! meets it. Nothing here holds the password.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Enum, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire::VncOutcome;
use uuid::Uuid;

/// The VNC port of krfb (LVS-001).
pub const SCREEN_SHARING_PORT: u16 = 5900;

/// K1 `ScreenSharingSetupState`, stored as `lower_snake` text (K2 0132).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "ScreenSharingSetupState")]
pub enum SetupState {
    /// The hub holds the request; the daemon has not answered yet.
    Pending,
    /// The daemon set the VNC password of krfb and the hub stored it.
    Set,
    /// The computer has no krfb (LVS-002).
    NoServer,
    /// The daemon could not set the password.
    Failed,
}

impl SetupState {
    const ALL: [Self; 4] = [Self::Pending, Self::Set, Self::NoServer, Self::Failed];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Set => "set",
            Self::NoServer => "no_server",
            Self::Failed => "failed",
        }
    }

    pub(super) fn from_text(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.as_str() == text)
    }
}

/// K1 `ScreenSharingSetup`: the last setup the operator asked for on one device.
#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
#[graphql(name = "ScreenSharingSetup")]
pub struct ScreenSharingSetup {
    /// The request ID the daemon sees in `Accepted` (K8 Section 11).
    #[graphql(skip)]
    pub request: Uuid,
    pub state: SetupState,
    pub requested_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    /// One sentence for the operator; never holds the password.
    pub message: Option<String>,
}

const SET: &str = "Screen sharing is on: the daemon set a new VNC password for krfb.";
const NO_SERVER: &str = "This computer has no krfb. Install the package krfb, then use Turn on \
                         screen sharing again.";
const FAILED: &str = "The daemon could not set the VNC password of krfb. Use Turn on screen \
                      sharing again.";

/// What a report does to the device's setup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finish {
    pub state: SetupState,
    pub message: &'static str,
    /// Whether the report brings a password to store.
    pub stores_password: bool,
    /// Whether a setup row exists to finish; a replacement on a device that was never asked
    /// finishes none.
    pub finishes_row: bool,
}

/// Why a report is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The password is missing with `set`, or present without it.
    Malformed,
    /// The request is not the device's open one (K8 Section 11, `409 STALE`).
    Stale,
}

/// How the daemon's report meets the device's setup `open`: a report of a request must name
/// the pending one; `request: None` with `set` is the replacement of LVS-006, which needs no
/// open request.
///
/// # Errors
/// [`Refused`] when the report is not taken.
pub fn judge(
    open: Option<&ScreenSharingSetup>,
    (request, outcome, has_password): (Option<Uuid>, VncOutcome, bool),
) -> Result<Finish, Refused> {
    if has_password != (outcome == VncOutcome::Set) {
        return Err(Refused::Malformed);
    }
    let finishes_row = match request {
        Some(request) => {
            let pending = open.filter(|setup| setup.state == SetupState::Pending);
            if pending.is_none_or(|setup| setup.request != request) {
                return Err(Refused::Stale);
            }
            true
        }
        None if outcome == VncOutcome::Set => {
            open.is_some_and(|setup| setup.state == SetupState::Pending)
        }
        None => return Err(Refused::Stale),
    };
    let (state, message) = match outcome {
        VncOutcome::Set => (SetupState::Set, SET),
        VncOutcome::NoServer => (SetupState::NoServer, NO_SERVER),
        VncOutcome::Failed => (SetupState::Failed, FAILED),
    };
    Ok(Finish {
        state,
        message,
        stores_password: has_password,
        finishes_row,
    })
}
