//! One join to a hub (2.6, F-7), and the address that the account gives later (HMD-082). The invite and the
//! address go on standard input, and neither they nor what the link says is logged (LOG-007).

use std::{
    ffi::OsString,
    net::{Ipv4Addr, TcpListener},
    path::Path,
    time::Duration,
};

use serde::Serialize;
use tauri_plugin_log::log;
use zeroize::Zeroizing;

use super::{LinkError, PROGRAM, environment, folder, folder::LinkFolders, folders, printed};
use crate::carried::run::{ExchangeError, Invocation, exchange};

/// `join` gives up after 30 s by itself; this is the shell's own limit.
const JOIN_LIMIT: Duration = Duration::from_secs(45);
/// `hub-address` gives up after 10 s by itself.
const OFFER_LIMIT: Duration = Duration::from_secs(15);

/// Gives this computer's device link the hub's address, off this thread. The link takes it only when it is
/// the hub that it joined (HMD-082). A computer with no link has nothing to give it to.
pub fn offer_address(address: &str) {
    let Ok(folders) = folders() else { return };
    let Some(program) = crate::carried::program(PROGRAM).filter(|_| folders.device.is_dir()) else {
        return;
    };
    let line = Zeroizing::new(format!("{address}\n"));
    std::thread::spawn(move || {
        let env = environment(|name| std::env::var_os(name));
        if offer(&program, &folders.device, &line, &env).is_err() {
            log::warn!("the device link did not take the address that the account gave");
        }
    });
}

pub fn offer(
    program: &Path,
    folder: &Path,
    line: &str,
    env: &[(&'static str, OsString)],
) -> Result<(), LinkError> {
    let (verb, state, folder) = (
        OsString::from("hub-address"),
        OsString::from("-state"),
        folder.as_os_str().to_owned(),
    );
    let invocation = Invocation {
        program,
        args: &[&verb, &state, &folder],
        env,
        limit: OFFER_LIMIT,
    };
    exchange(&invocation, Some(line.as_bytes()))
        .map(drop)
        .map_err(|_| LinkError::Failed)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Joined {
    pub fingerprint: String,
    pub port: u16,
}

/// The folder is removed when the join fails.
pub fn join(
    program: &Path,
    folders: &LinkFolders,
    invite: &str,
    env: &[(&'static str, OsString)],
) -> Result<Joined, LinkError> {
    folders.prepare_next().map_err(|_| LinkError::Folder)?;
    let joined = join_into(program, &folders.next, invite, env);
    if joined.is_err() {
        let _ = folders.prepare_next();
    }
    joined
}

fn join_into(
    program: &Path,
    next: &Path,
    invite: &str,
    env: &[(&'static str, OsString)],
) -> Result<Joined, LinkError> {
    let (verb, state, next_path) = (
        OsString::from("join"),
        OsString::from("-state"),
        next.as_os_str().to_owned(),
    );
    let invocation = Invocation {
        program,
        args: &[&verb, &state, &next_path],
        env,
        limit: JOIN_LIMIT,
    };
    let printed = exchange(&invocation, Some(invite.as_bytes())).map_err(|error| match error {
        ExchangeError::Exited { said, .. } => printed::join_failure(&said.text()),
        _ => LinkError::Failed,
    })?;
    let fingerprint =
        printed::fingerprint(&String::from_utf8_lossy(&printed)).ok_or(LinkError::Failed)?;
    let port = free_port().ok_or(LinkError::Failed)?;
    folder::write_port(next, port).map_err(|_| LinkError::Folder)?;
    Ok(Joined { fingerprint, port })
}

fn free_port() -> Option<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
    listener.local_addr().ok().map(|address| address.port())
}
