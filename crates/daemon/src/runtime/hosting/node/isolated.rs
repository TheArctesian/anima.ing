//! A hosting-only process for a desktop user who belongs to docker (H347).
//! The desktop retains the enrolment and the Link. It hands a current credential
//! only to the locked UID set by root, over a peer-checked local socket.
use std::{
    fs, io,
    os::unix::fs::{MetadataExt as _, PermissionsExt as _},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
    time::Duration,
};

use super::{CLAIM_EVERY, Hosting, HubTarget, flags, poll};
use crate::{
    applications::Client,
    config::{home::Home, origin::Reach, private_file::running_user},
    hub::{HubClient, TIMEOUT, link_identity::LinkIdentity},
    token_store::{Credential, TokenStore},
    units::applications::isolation::{ACCOUNT, FILE, RECORD},
};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _, copy_bidirectional},
    net::{UnixListener, UnixStream},
    task::JoinSet,
    time::{sleep, timeout},
};
use uuid::Uuid;
use zeroize::Zeroizing;

const SESSION: &str = "/run/anima-host-owner/session";
const WAIT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Users {
    owner: u32,
    worker: u32,
}

impl Users {
    fn parse(text: &str) -> Option<Self> {
        let (owner, worker) = text.trim().split_once(':')?;
        let owner = owner.parse().ok()?;
        let worker = worker.parse().ok()?;
        (owner != 0 && worker != 0 && owner != worker).then_some(Self { owner, worker })
    }

    pub(super) fn installed() -> Option<Self> {
        if !Path::new(FILE).is_file() {
            return None;
        }
        let meta = fs::symlink_metadata(RECORD).ok()?;
        if !meta.is_file() || meta.uid() != 0 || meta.mode() & 0o022 != 0 {
            return None;
        }
        let pair = Self::parse(&fs::read_to_string(RECORD).ok()?)?;
        let worker = nix::unistd::User::from_name(ACCOUNT).ok()??;
        (worker.uid.as_raw() == pair.worker).then_some(pair)
    }
}

fn bind(path: &Path) -> io::Result<UnixListener> {
    let dir = fs::symlink_metadata(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    if !dir.is_dir() || dir.uid() != running_user()? || dir.mode() & 0o022 != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    match fs::remove_file(path) {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e),
    }
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o622))?;
    Ok(listener)
}

// The socket name pins each transport to the observed hub, even across relinks.
fn transport(origin: &str) -> Option<PathBuf> {
    let hash = daemon_core::source_jobs::link_fingerprint(origin)?;
    Some(Path::new("/run/anima-host-owner").join(hash))
}

async fn binding(target: &HubTarget) -> Option<(Option<LinkIdentity>, String)> {
    match target.origin.reach() {
        Reach::Https(_) => Some((None, String::new())),
        Reach::LinkSocket(_) => {
            let link = LinkIdentity::observe(&target.origin).await?;
            let text = link.origin().to_owned();
            Some((Some(link), text))
        }
        Reach::OwnLinkSocket => None,
    }
}

pub(super) async fn serve(home: &Home, target: &HubTarget, users: Users) {
    if running_user().ok() != Some(users.owner) {
        return;
    }
    let Some((identity, origin)) = binding(target).await else {
        return;
    };
    let Ok(listener) = bind(Path::new(SESSION)) else {
        return;
    };
    let Some(mut jobs) = forwarding(target, users.worker, identity.as_ref()) else {
        return;
    };
    loop {
        let connection = tokio::select! {
            _ = jobs.join_next(), if !jobs.is_empty() => return,
            () = sleep(CLAIM_EVERY) => None,
            next = listener.accept() => Some(next),
        };
        if Users::installed() != Some(users) {
            return;
        }
        if let Some(link) = &identity
            && !link.current().await
        {
            return;
        }
        match connection {
            Some(Ok((stream, _))) if peer(&stream, users.worker) => {
                answer(stream, home, target, &origin).await;
            }
            Some(Err(_)) => return,
            _ => (),
        }
    }
}

async fn answer(mut stream: UnixStream, home: &Home, target: &HubTarget, origin: &str) {
    if !matches!(
        timeout(WAIT, offer(&mut stream, home, target, origin)).await,
        Ok(Ok(()))
    ) {
        tracing::debug!("Hosting session unavailable.");
    }
}

fn forwarding(
    target: &HubTarget,
    worker: u32,
    identity: Option<&LinkIdentity>,
) -> Option<JoinSet<()>> {
    let mut jobs = JoinSet::new();
    if let Some(link) = identity {
        let socket = bind(&transport(link.origin())?).ok()?;
        let hub = target.hub.bound_link(link.clone())?;
        jobs.spawn(forward(socket, hub, worker));
    }
    Some(jobs)
}

fn peer(stream: &UnixStream, uid: u32) -> bool {
    stream.peer_cred().is_ok_and(|p| p.uid() == uid)
}

async fn forward(listener: UnixListener, hub: HubClient, worker: u32) {
    let mut streams = JoinSet::new();
    loop {
        tokio::select! {
            _ = streams.join_next(), if !streams.is_empty() => (),
            next = listener.accept(), if streams.len() < 32 => {
                let Ok((mut socket, _)) = next else { return };
                if !peer(&socket, worker) { continue; }
                let Ok(Some(mut remote)) = timeout(WAIT, hub.hosting_stream()).await else { continue };
                streams.spawn(async move {
                    if copy_bidirectional(&mut socket, &mut remote).await.is_err() {
                        tracing::debug!("Hosting link closed during a transfer.");
                    }
                });
            }
        }
    }
}

async fn offer(
    socket: &mut UnixStream,
    home: &Home,
    target: &HubTarget,
    origin: &str,
) -> io::Result<()> {
    let credential = target
        .credential()
        .await
        .ok_or(io::ErrorKind::NotConnected)?;
    let (enabled, unclean) = flags(home.dir());
    socket.write_all(target.device.as_bytes()).await?;
    socket
        .write_all(&[u8::from(enabled), u8::from(unclean)])
        .await?;
    socket.write_all(origin.as_bytes()).await?;
    socket.write_u8(0).await?;
    socket.write_all(&credential.render()).await?;
    socket.shutdown().await
}

struct Session {
    device: Uuid,
    flags: (bool, bool),
    origin: String,
    credential: Credential,
}

async fn read(users: Users) -> Option<Session> {
    let stream = UnixStream::connect(SESSION).await.ok()?;
    receive(stream, users.owner).await
}

async fn receive(stream: UnixStream, owner: u32) -> Option<Session> {
    if !peer(&stream, owner) {
        return None;
    }
    let mut bytes = Zeroizing::new(Vec::with_capacity(4096));
    stream.take(4096).read_to_end(&mut bytes).await.ok()?;
    if bytes.len() == 4096 {
        return None;
    }
    let device = Uuid::from_slice(bytes.get(..16)?).ok()?;
    let flags = (*bytes.get(16)? == 1, *bytes.get(17)? == 1);
    let mut parts = bytes.get(18..)?.splitn(2, |byte| *byte == 0);
    let origin = std::str::from_utf8(parts.next()?).ok()?.to_owned();
    let credential = Credential::from_record(parts.next()?).ok()?;
    if credential.expires_at <= chrono::Utc::now() || device.is_nil() {
        return None;
    }
    Some(Session {
        device,
        flags,
        origin,
        credential,
    })
}

pub(crate) async fn current(origin: &str) -> bool {
    let Some(users) = Users::installed() else {
        return false;
    };
    timeout(WAIT, read(users))
        .await
        .ok()
        .flatten()
        .is_some_and(|s| s.origin == origin)
}

async fn open(home: &Home, s: &Session, users: Users) -> Option<(HubTarget, Hosting)> {
    let origin = s.credential.hub.clone();
    let (hub, client) = match origin.reach() {
        Reach::Https(url) if s.origin.is_empty() => (
            HubClient::new(url.clone(), TIMEOUT).ok()?,
            Client::enrolled(&origin, s.device).await?,
        ),
        Reach::LinkSocket(_) => (
            HubClient::hosting_link(&transport(&s.origin)?, users.owner).ok()?,
            Client::worker(&s.origin, s.device)?,
        ),
        _ => return None,
    };
    let target = HubTarget {
        hub: Arc::new(hub),
        device: s.device,
        origin,
        tokens: TokenStore::open(home),
        keeps_grok: Arc::default(),
    };
    Some((target, Hosting::with(client, home, s.device)?))
}

/// Entry of the hosting system unit. There is no enrolment, renewal or metrics loop here.
pub async fn worker() -> ExitCode {
    let Some(users) = Users::installed() else {
        return ExitCode::FAILURE;
    };
    let home = Home::at("/var/lib/anima-host".into());
    if running_user().ok() != Some(users.worker) || home.ensure().is_err() {
        return ExitCode::FAILURE;
    }
    let Some(owner) = crate::applications::Owner::of_this_computer() else {
        return ExitCode::FAILURE;
    };
    let mut running = None;
    loop {
        if !owner.is_installed() {
            sleep(CLAIM_EVERY).await;
            continue;
        }
        let Ok(Some(s)) = timeout(WAIT, read(users)).await else {
            sleep(CLAIM_EVERY).await;
            continue;
        };
        if running.is_none() {
            let Some((target, hosting)) = open(&home, &s, users).await else {
                return ExitCode::FAILURE;
            };
            running = Some((target, hosting, s.origin.clone()));
        }
        let Some((target, hosting, origin)) = running.as_mut() else {
            return ExitCode::FAILURE;
        };
        if target.device != s.device || target.origin != s.credential.hub || *origin != s.origin {
            return ExitCode::FAILURE;
        }
        poll(s.flags, (target, Arc::new(s.credential.token)), hosting).await;
        sleep(CLAIM_EVERY).await;
    }
}

#[cfg(test)]
mod tests;
