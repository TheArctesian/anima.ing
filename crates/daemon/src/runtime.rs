//! `anima-daemon run`: sampling, probing, usage reading and pushing are separate tasks, so a slow one never delays sampling (MET-014, K8 Section 7).

mod agent_usage;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod jobs;
mod link_wait;
#[cfg(target_os = "linux")]
mod managed_code;
#[cfg(target_os = "linux")]
mod managed_transcripts;
#[cfg(unix)]
pub mod model_work;
#[cfg(unix)]
pub(crate) mod node_sessions;
#[cfg(unix)]
pub mod old_origin;
#[cfg(target_os = "linux")]
pub(crate) mod owner_socket;
mod sampling;
#[cfg(unix)]
mod sign_ins;
#[cfg(target_os = "linux")]
mod source_work;
mod storage;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod test_builders;
pub(crate) mod thread_content;
#[cfg(unix)]
pub(crate) mod thread_sync;
mod token_wait;
#[cfg(target_os = "linux")]
mod workspaces;

use std::sync::atomic::{AtomicBool, Ordering};
use std::{path::PathBuf, sync::Arc};

use chrono::Utc;
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep_until};
use uuid::Uuid;

use crate::config::home::{Home, HomeError};
use crate::hub::{HubClient, HubError, TIMEOUT};
use crate::keys::{keeper::Keeper, store::KeyStore};
use crate::push::{Event, Pusher, pacing::RHYTHM};
use crate::readers::Platform;
use crate::report;
#[cfg(target_os = "linux")]
use crate::screen_sharing::{Host, ScreenSharing};
use crate::token_store::{Credential, TokenStore, TokenStoreError};
use agent_usage::{count, counting};
use link_wait::LinkWatch;

/// One enrolled hub destination, shared by independent publishing and command tasks.
#[derive(Clone)]
pub(crate) struct HubTarget {
    pub(crate) hub: Arc<HubClient>,
    pub(crate) device: Uuid,
    pub(crate) origin: crate::config::origin::Origin,
    pub(crate) tokens: TokenStore,
}

impl HubTarget {
    /// The token of this hub, while it is not expired; `None` when it cannot be read.
    pub(crate) async fn credential(&self) -> Option<Credential> {
        let tokens = self.tokens.clone();
        let credential = tokio::task::spawn_blocking(move || tokens.load())
            .await
            .ok()?
            .ok()??;
        (credential.hub == self.origin && credential.expires_at > Utc::now()).then_some(credential)
    }
}

/// Far more than a slow push can build up.
const CHANNEL_ROOM: usize = 64;

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error(
        "this daemon is not enrolled: run `anima-daemon enrol -` (the code on standard input) first"
    )]
    NotEnrolled,
    #[error("{0}")]
    Home(#[from] HomeError),
    #[error("{0}")]
    Token(#[from] TokenStoreError),
    #[error("{0}")]
    Client(#[from] HubError),
    #[error("sampling stopped")]
    SamplingStopped,
    #[error("the token was issued by another hub than the configuration names")]
    OriginMismatch,
    #[cfg(unix)]
    #[error("{0}")]
    Move(#[from] old_origin::MoveError),
    #[error("the socket of anima-link passes its check now; starting again to move to it")]
    LinkAppeared,
    /// The token is deleted so that `anima-local-hub` enrols the daemon again at its next start (HMD-046, HM-T35).
    #[error("the hub refused the token; it is deleted, and the next start of the hub enrols again")]
    TokenRefused,
    /// The delete of the token waits for the person in the Keychain (R-322), so the token is still stored.
    #[error(
        "the hub refused the token; it is not deleted yet: this computer's daemon needs you to allow it in the Keychain"
    )]
    TokenRefusedKept,
}

#[derive(Debug, PartialEq, Eq)]
enum PushEnd {
    SamplingStopped,
    TokenRefused,
}

/// With `hosted_hub` it reads that container, not the machine (HMD-071), and a refused token ends the run (HM-T35).
///
/// # Errors
/// [`RunError`] when setup fails, sampling ends before `stop`, or with `hosted_hub` the hub refuses the token.
pub async fn run(
    home: &Home,
    hosted_hub: Option<PathBuf>,
    stop: impl Future<Output = ()>,
) -> Result<(), RunError> {
    let mut stop = std::pin::pin!(stop);
    // A token read that waits for the person in the Keychain does not end the run (R-322).
    let credential = tokio::select! {
        read = token_wait::credential(home) => read?,
        () = &mut stop => {
            report::stopping();
            return Ok(());
        }
    };
    let (pusher, device, link) = prepare(home, credential).await?;
    let (sender, receiver) = mpsc::channel(CHANNEL_ROOM);
    let refusal_ends = hosted_hub.is_some();
    #[cfg(target_os = "linux")]
    let mut host_readers = sampling::host_readers(refusal_ends, &sender);
    #[cfg(unix)]
    let model = model_work::begin(home, refusal_ends, device, pusher.runtime_target());
    let probing = tokio::spawn(sampling::probe(Platform::current(), sender.clone()));
    let stopping = Arc::new(AtomicBool::new(false));
    let usage = tokio::spawn(count(
        counting(home, |name| std::env::var(name).ok()),
        sender.clone(),
        Arc::clone(&stopping),
    ));
    let source = sampling::source(hosted_hub);
    let mut sharing = shared_tasks(home, &sender, &pusher);
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let mut managed = managed_tasks(home, pusher.runtime_target());
    let mut sampling = tokio::spawn(sampling::sample(source, sender));
    report::running(device);
    let outcome = tokio::select! {
        ended = push(pusher, receiver, refusal_ends) => match ended {
            PushEnd::SamplingStopped => Err(RunError::SamplingStopped),
            PushEnd::TokenRefused => Err(forget_refused(home)),
        },
        () = link_wait::passed(&link) => Err(RunError::LinkAppeared),
        ended = &mut sampling => {
            report::sampling_ended(&ended);
            Err(RunError::SamplingStopped)
        }
        () = &mut stop => {
            report::stopping();
            Ok(())
        }
    };
    sampling.abort();
    #[cfg(target_os = "linux")]
    host_readers.abort_all();
    // Aborting drops a probe that is running, and its child with it (`kill_on_drop`).
    probing.abort();
    // A read on a blocking thread ignores an abort; the flag ends it between two lines.
    stopping.store(true, Ordering::Relaxed);
    usage.abort();
    sharing.abort_all();
    #[cfg(unix)]
    model_work::end(model).await;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    managed.abort_all();
    outcome
}

/// The tasks that share what the node holds for the person: sessions and sign-ins (K8 13, 14).
fn shared_tasks(
    home: &Home,
    sender: &mpsc::Sender<Event>,
    pusher: &Pusher,
) -> tokio::task::JoinSet<()> {
    #[cfg(unix)]
    let env = |name: &str| std::env::var(name).ok();
    #[cfg(windows)]
    let mut tasks = tokio::task::JoinSet::new();
    #[cfg(unix)]
    let mut tasks = node_sessions::begin(home, sender.clone(), pusher.runtime_target(), env);
    tasks.spawn(storage::browse::run(
        home.dir().to_owned(),
        pusher.runtime_target(),
        pusher.browse.subscribe(),
        pusher.folders.subscribe(),
    ));
    tasks.spawn(storage::run(
        home.dir().join("storage-folders.json"),
        pusher.folders.subscribe(),
        sender.clone(),
    ));
    #[cfg(unix)]
    {
        if env("ANIMA_LOCATION_GPSD").as_deref() == Some("1") {
            tasks.spawn(crate::push::location::gpsd::report(
                home.clone(),
                pusher.runtime_target().device,
            ));
        }
        sign_ins::begin(
            &mut tasks,
            (home, sender.clone(), pusher.runtime_target()),
            env,
        );
    }
    tasks
}

#[cfg(target_os = "linux")]
fn managed_tasks(home: &Home, target: HubTarget) -> tokio::task::JoinSet<()> {
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn(managed_code::run(home.clone(), target.clone()));
    tasks.spawn(workspaces::run(home.clone(), target.clone()));
    tasks.spawn(workspaces::handoffs::run(target.clone()));
    tasks.spawn(source_work::run(home.clone(), target.clone()));
    tasks.spawn(jobs::run(home.clone(), target.clone()));
    tasks.spawn(managed_transcripts::run(home.clone(), target));
    tasks
}

/// The tasks of a Mac that take work of the hub: the native jobs (task W4-mac).
#[cfg(target_os = "macos")]
fn managed_tasks(home: &Home, target: HubTarget) -> tokio::task::JoinSet<()> {
    let mut tasks = tokio::task::JoinSet::new();
    #[cfg(target_arch = "aarch64")]
    tasks.spawn(test_builders::run(home.clone(), target.clone()));
    tasks.spawn(jobs::run(home.clone(), target));
    tasks
}

#[cfg_attr(
    windows,
    expect(
        clippy::unused_async,
        reason = "only the move of an old enrolment awaits, and Windows has none"
    )
)]
async fn prepare(
    home: &Home,
    credential: Option<Credential>,
) -> Result<(Pusher, Uuid, LinkWatch), RunError> {
    let config = home.read_config()?.ok_or(RunError::NotEnrolled)?;
    let store = TokenStore::open(home);
    let credential = credential.ok_or(RunError::NotEnrolled)?;
    #[cfg(unix)]
    let old_origin::Start {
        enrolled: old_origin::Enrolled { config, credential },
        watch: link,
        socket,
    } = old_origin::at_start(home, &store, old_origin::Enrolled { config, credential }).await?;
    #[cfg(windows)]
    let (link, socket) = ((), home.link_socket());
    if credential.hub != config.hub {
        return Err(RunError::OriginMismatch);
    }
    let hub = HubClient::reaching(config.hub.reach(), &socket, TIMEOUT)?;
    let pusher = Pusher::new(hub, config.device, credential, store)
        .with_keys(Keeper::open(KeyStore::open(home)))
        .with_device_key(crate::device_key::KeyStore::open(home))
        .with_marks(home.clone());
    #[cfg(target_os = "linux")]
    let pusher = pusher.with_updates(crate::update::fetch::Updates::open(home.dir()));
    #[cfg(target_os = "linux")]
    let pusher = pusher.with_screen_sharing(ScreenSharing::open(
        home,
        Host::of_this_user(|name| std::env::var(name).ok()),
    ));
    Ok((pusher, config.device, link))
}

/// The key cache went with the refusal (R-147); a delete that waits in the Keychain leaves the token stored.
fn forget_refused(home: &Home) -> RunError {
    refusal_end(TokenStore::open(home).forget(), || {
        if let Err(error) = crate::keychain_wait::mark(home, true) {
            report::keychain_mark_refused(&error);
        }
    })
}

fn refusal_end(forgot: Result<(), TokenStoreError>, mark: impl FnOnce()) -> RunError {
    match forgot {
        Ok(()) => RunError::TokenRefused,
        Err(TokenStoreError::KeychainWaits) => {
            report::forget_waits();
            mark();
            RunError::TokenRefusedKept
        }
        Err(error) => error.into(),
    }
}

async fn push(
    mut pusher: Pusher,
    mut events: mpsc::Receiver<Event>,
    refusal_ends: bool,
) -> PushEnd {
    let mut next = Instant::now() + RHYTHM;
    loop {
        tokio::select! {
            event = events.recv() => match event {
                Some(event) => pusher.accept(event),
                None => return PushEnd::SamplingStopped,
            },
            () = sleep_until(next) => {
                let wait = pusher.push_due(Utc::now()).await;
                if refusal_ends && pusher.is_stopped() {
                    return PushEnd::TokenRefused;
                }
                while let Ok(event) = events.try_recv() {
                    pusher.accept(event);
                }
                next = Instant::now() + wait;
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
