//! The daemon's log lines: what happened, by code or cause, never a token, a code or a body (LOG-007).

pub mod log_file;

use daemon_core::agent_usage::UsageState;
use daemon_core::wire::RefusalCode;

use crate::config::agent_usage::SettingsError;
use crate::hub::answer::Cause;
use crate::token_store::TokenStoreError;

pub fn batch_dropped(code: RefusalCode, points: usize) {
    tracing::warn!(
        code = code.as_str(),
        points,
        "the hub refused a batch; dropped it"
    );
}

pub fn push_failed(cause: Cause) {
    tracing::warn!(%cause, "push failed; keeping the points");
}

pub fn hub_cannot_store() {
    tracing::warn!("the hub cannot store now; keeping the points");
}

pub fn hub_back() {
    tracing::info!("the hub answers again");
}

pub fn token_refused(code: RefusalCode) {
    tracing::error!(
        code = code.as_str(),
        "the hub refused the daemon's token; pushing stopped, sampling goes on"
    );
}

pub fn token_accepted_again() {
    tracing::info!("the hub accepts the token again");
}

pub fn token_store_changed() {
    tracing::info!("the token store changed; pushing again");
}

pub fn renewed() {
    tracing::info!("the daemon token was renewed");
}

pub fn renewal_not_stored(error: &TokenStoreError) {
    tracing::error!(%error, "the new token could not be stored; keeping the current one");
}

/// Once, when the save of a renewed token first waits for the person in the Keychain (R-322).
pub fn renewal_waits() {
    tracing::warn!(
        "this computer's daemon needs you to allow it in the Keychain to store its renewed token: click Always Allow in the window of macOS; it keeps the current token, which the hub accepts until the new one is used, and tries again every 30 s, after 10 minutes every 5 minutes"
    );
}

pub fn renewal_unsure(error: &TokenStoreError) {
    tracing::error!(%error, "the renewed token could not be stored; keeping it and the current one, and trying again");
}

/// The delete of a token that the hub refused waits for the person in the Keychain (R-322).
pub fn forget_waits() {
    tracing::warn!(
        "the refused token could not be deleted: this computer's daemon needs you to allow it in the Keychain; click Always Allow in the window of macOS"
    );
}

pub fn renewal_refused(code: RefusalCode) {
    tracing::warn!(code = code.as_str(), "renewal refused");
}

pub fn renewal_failed(cause: Cause) {
    tracing::warn!(%cause, "renewal failed; trying again in an hour");
}

pub fn running(device: uuid::Uuid) {
    tracing::info!(%device, "the daemon is running");
}

pub fn agent_usage(state: UsageState) {
    tracing::info!(state = state.as_str(), "agent usage counts");
}

/// Once at start: the settings of the agent usage cannot be read, so it is off (AIS-008).
pub fn agent_usage_settings_refused(error: &SettingsError) {
    tracing::error!(%error, "agent usage counts are off until the settings file is corrected");
}

/// The plan limit of Grok was not read in this read of the accounts (AU-21): the kind of the
/// failure only, never the token, a byte of the sign-in file or of the answer (LOG-007).
pub fn grok_limit_unread(error: &dyn std::error::Error) {
    tracing::debug!(%error, "no plan limit of Grok in this read");
}

/// The status of Anima OS could not be read: the batches go without the report (R-905). The
/// error has a fixed text, never the device's words (LOG-007).
#[cfg(target_os = "linux")]
pub fn os_update_unreadable(error: &crate::readers::os_socket::Unreadable) {
    tracing::warn!(%error, "the batches go without the report of Anima OS until a read works");
}

/// The checks of this machine could not be read: the batches keep the report before, which the hub
/// marks as out of date (AOS-048). The error has a fixed text (LOG-007).
#[cfg(target_os = "linux")]
pub fn machine_check_unreadable(error: &crate::readers::os_socket::Unreadable) {
    tracing::warn!(%error, "the checks of this machine wait for the next read");
}

pub fn agent_usage_read_failed() {
    tracing::error!("reading the agent session files stopped: its task panicked");
}

pub fn stopping() {
    tracing::info!("the daemon is stopping");
}

pub fn sampling_ended(ended: &Result<(), tokio::task::JoinError>) {
    if ended.is_err() {
        sampling_panicked();
    } else {
        sampling_returned();
    }
}

fn sampling_panicked() {
    tracing::error!("sampling stopped: its task panicked");
}

fn sampling_returned() {
    tracing::error!("sampling stopped before the daemon was told to stop");
}

/// An old link origin that did not move; the move is asked for again each minute (R-317).
#[cfg(unix)]
pub fn old_origin_waits(socket: &std::path::Path) {
    tracing::warn!(
        socket = %socket.display(),
        "enrolled with an old link origin: sending through this socket of anima-link, only to the link of this user that passes the check, until the move to it"
    );
}

#[cfg(unix)]
pub fn moved() {
    tracing::info!("the old link origin moved to the socket of anima-link");
}

#[cfg(unix)]
pub fn move_failed(error: &crate::runtime::old_origin::MoveError) {
    tracing::error!(%error, "the old link origin could not move; trying again at the next start");
}

pub fn log_file_refused(error: &std::io::Error) {
    tracing::error!(%error, "the log file could not be opened; logging to standard error");
}

/// Once, when the first read of the token waits for the Keychain (R-322).
pub fn keychain_waits() {
    tracing::warn!(
        "this computer's daemon needs you to allow it in the Keychain: click Always Allow in the window of macOS; it reads the token again every 30 s, after 10 minutes every 5 minutes"
    );
}

pub fn keychain_answered() {
    tracing::info!("the Keychain answered the read of the token");
}

pub fn keychain_mark_refused(error: &std::io::Error) {
    tracing::warn!(%error, "the mark of the wait for the Keychain could not be changed");
}

pub fn run_ended(error: &dyn std::error::Error) {
    tracing::error!(%error, "the daemon stopped on an error");
}

pub fn servers_swept(ended: usize) {
    if ended > 0 {
        tracing::info!(ended, "ended the model servers of an earlier run");
    }
}

pub fn unpacks_cleared(cleared: usize) {
    if cleared > 0 {
        tracing::info!(cleared, "removed runtime installs that an earlier run left");
    }
}

pub fn model_folder_failed(error: &std::io::Error) {
    tracing::warn!(%error, "a folder of model work");
}

pub fn model_work_off(error: &dyn std::error::Error) {
    tracing::warn!(%error, "this daemon takes no model work");
}

pub fn model_work_ended(error: &tokio::task::JoinError) {
    tracing::error!(%error, "the model work loop ended");
}

pub fn switch_unreadable(error: &crate::config::private_file::PrivateFileError) {
    tracing::warn!(%error, "the switch file does not read, so the switch is off");
}

pub fn voice_switch_unreadable(error: &dyn std::error::Error) {
    tracing::warn!(%error, "the voice models are off");
}

pub fn voice_model_failed(cause: daemon_core::model_work::cause::Cause) {
    tracing::warn!(cause = cause.as_str(), "a voice model did not load");
}

/// Once for each time that the reads begin to fail.
pub fn model_sockets_unread(runtime: &str, error: &std::io::Error) {
    tracing::warn!(runtime, %error, "the sockets of a model server did not read; keeping its address back and reading again");
}

pub fn model_server_exposed(runtime: &str, socket: &daemon_core::model_work::loopback::Socket) {
    let (address, port) = (socket.address, socket.port);
    tracing::warn!(runtime, protocol = ?socket.protocol, %address, port, "a model server was not private to this machine; ended it");
}

pub fn model_server_escaped(error: &std::io::Error) {
    tracing::warn!(%error, "a model server is not contained");
}

/// Before a probe: the server did not prove that it owns its port, so it does not get the key.
pub fn model_server_refused(runtime: &str, port: u16) {
    tracing::warn!(
        runtime,
        port,
        "a model server did not prove that it owns its port; sent it nothing"
    );
}

pub fn model_server_unread(runtime: &str) {
    tracing::warn!(
        runtime,
        "the sockets of a model server did not read for 30 seconds; ended it"
    );
}

pub fn claim_failed(cause: Cause) {
    tracing::warn!(%cause, "a claim of model work failed");
}

pub fn unit_older(file: &std::path::Path) {
    tracing::warn!(
        file = %file.display(),
        "the unit file is older than this daemon; run `anima-daemon install` again (with --system and sudo for the system unit)"
    );
}

pub fn unit_refresh_failed(error: &dyn std::error::Error) {
    tracing::warn!(%error, "the unit file was not refreshed");
}

pub fn device_key_failed(error: &crate::device_key::KeyError) {
    tracing::error!(%error, "the device key could not be used");
}

/// A daemon enrolled before task W7 waits for the identity of its hub, which the next accepted
/// push gives (K8 Section 12, R-812).
pub fn device_key_waits_for_hub() {
    tracing::info!(
        "this daemon was enrolled before device keys and does not know the identity of its hub yet; it gives the hub a key once a push answer names the hub"
    );
}

/// The identity of the hub came with an accepted push; it is not secret (K8 Section 12).
pub fn device_key_hub_learned(hub: uuid::Uuid) {
    tracing::info!(%hub, "the hub gave its identity; this daemon now gives it a device key");
}

/// The key identifier is public: the operator compares it with the one on the device's page
/// before confirming the key (K10 Section 15.4).
pub fn device_key_given(state: daemon_core::wire::KeyState, key: &daemon_core::device_key::KeyId) {
    match state {
        daemon_core::wire::KeyState::Confirmed => {
            tracing::info!(%key, "the hub confirmed the device key");
        }
        daemon_core::wire::KeyState::Waiting => device_key_waiting(key),
    }
}

fn device_key_waiting(key: &daemon_core::device_key::KeyId) {
    tracing::warn!(
        %key,
        "the device key waits for you: compare this key identifier with the one on the device's page in Anima, then confirm it there; until then the hub gives this device no work"
    );
}

pub fn device_key_refused(code: RefusalCode) {
    tracing::warn!(code = code.as_str(), "the hub refused the device key");
}

pub fn device_key_not_given(cause: Cause) {
    tracing::warn!(%cause, "the device key could not be given to the hub; trying again");
}

/// The daemon refused the update to `version` before it asked the second unit (K8 Section 8.1):
/// a fixed cause, never text of the record.
pub fn update_refused(version: impl std::fmt::Display, cause: &'static str) {
    tracing::warn!(%version, cause, "the update of this daemon was refused");
}

/// A file of the update could not be written; `what` names it, never its content.
pub fn update_not_written(what: &'static str, kind: std::io::ErrorKind) {
    tracing::warn!(%kind, "{what} of the update could not be written");
}

/// What the daemon does about the sleep of this computer changed.
pub fn keep_awake(state: daemon_core::wire::KeepAwakeState) {
    tracing::info!(?state, "the hold that keeps this computer awake changed");
}

/// This computer is to stay awake, but the daemon cannot hold it or cannot read its power source.
pub fn not_kept_awake(state: daemon_core::wire::KeepAwakeState) {
    tracing::warn!(?state, "this computer is not kept awake");
}
