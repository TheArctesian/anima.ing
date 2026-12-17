//! Native, per-user Windows Code. The hub sees a portable project root only.
use super::{
    claim::Advertised,
    policy::{self, Target},
    wire::{ClaimedLaunch, DispatchRequest, Evidence, EvidenceOutcome, NotCreated},
};
use crate::{
    config::{home::Home, private_file},
    hub::{
        HubClient,
        answer::Answer,
        remote_code::{Claimed, DispatchDecision},
    },
    token_store::{Credential, TokenStore},
};
use agent_threads::drive::{Mode, Program};
use chrono::Utc;
use daemon_core::wire::{Claim, Free, Switch, WorkArchitecture, WorkOs};
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};
use uuid::Uuid;

const ROOT: &str = "/Anima-Workspaces";

/// Only the interactive profile, never a redirected or system daemon.
#[must_use]
pub fn personal(dir: &Path) -> bool {
    std::env::var_os("LOCALAPPDATA")
        .is_some_and(|local| Path::new(&local).join("Anima/daemon") == dir)
        && std::env::var_os("USERPROFILE").is_some_and(|p| Path::new(&p).is_absolute())
        && private_file::folder_private(dir).unwrap_or(false)
}

#[must_use]
pub fn installed(name: &str) -> Option<PathBuf> {
    if !matches!(name, "codex" | "claude") {
        return None;
    }
    let local = PathBuf::from(std::env::var_os("USERPROFILE")?).join(".local/bin");
    std::iter::once(local)
        .chain(std::env::split_paths(&std::env::var_os("PATH")?))
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(format!("{name}.exe")))
        .find(|path| {
            path.is_file()
                && path
                    .ancestors()
                    .all(|part| anima_windows::files::secure(part, false).unwrap_or(false))
        })
}

fn program(home: &Home, tool: Program) -> Option<PathBuf> {
    let name = match tool {
        Program::Codex => "codex",
        Program::ClaudeCode => "claude",
        Program::Grok => return None,
    };
    installed(name).or_else(|| crate::provider_install::provider(home, name))
}
fn targets(home: &Home, config: &crate::config::Config) -> Option<Vec<Target>> {
    let settings = policy::read_file(home.dir()).ok()?;
    if !settings.threads || settings.ceiling != Mode::Ask {
        return None;
    }
    let sync: serde_json::Value =
        serde_json::from_slice(&private_file::read(&home.dir().join("thread-sync.json")).ok()??)
            .ok()?;
    let user = std::env::var_os("USERPROFILE")?;
    let root = policy::real(Path::new(&user))?.join("Anima-Workspaces");
    if sync["workspace"]
        != serde_json::json!({"path":root,"device":config.device,"hub":config.hub.as_text()})
        || sync["shareTranscripts"] != true
        || !private_file::folder_private(&root).ok()?
        || !settings.allowed_folders.contains(&root)
    {
        return None;
    }
    Some(
        settings
            .targets
            .into_iter()
            .filter(|row| row.folder == root && program(home, row.program).is_some())
            .map(|mut row| {
                row.folder = ROOT.into();
                row
            })
            .collect(),
    )
}
fn claim(device: Uuid) -> Claim {
    Claim {
        device,
        os: WorkOs::Windows,
        architecture: if cfg!(target_arch = "aarch64") {
            WorkArchitecture::Aarch64
        } else {
            WorkArchitecture::X86_64
        },
        switch: Switch::Off,
        applications: Switch::Off,
        free: Free {
            slots: 1,
            memory_bytes: 0,
            disk_bytes: 0,
        },
        types: vec![],
        kinds: vec![],
        holds: vec![],
        unclean: false,
        public_ports: None,
        adopted: None,
        build_recipes: None,
    }
}

struct Runner {
    home: Home,
    config: crate::config::Config,
    credential: Credential,
    hub: HubClient,
}
impl Runner {
    fn open(dir: &Path) -> Option<Self> {
        let home = Home::at(dir.to_owned());
        let config = home.read_config().ok()??;
        let credential = TokenStore::open(&home).load().ok()??;
        if credential.hub != config.hub || credential.expires_at <= Utc::now() {
            return None;
        }
        crate::device_key::KeyStore::sign_for(&home, config.device);
        let hub = HubClient::reaching(
            config.hub.reach(),
            &home.link_socket(),
            Duration::from_secs(32),
        )
        .ok()?;
        Some(Self {
            home,
            config,
            credential,
            hub,
        })
    }
    async fn poll(&self) -> Option<ClaimedLaunch> {
        let pairs = targets(&self.home, &self.config)?;
        let base = claim(self.config.device);
        let offer = Advertised::new(&base, Switch::Off, Switch::On, &pairs);
        let Answer::Accepted(Claimed::Work(value)) =
            self.hub.claim_threads(&self.credential.token, &offer).await
        else {
            return None;
        };
        let work: ClaimedLaunch = serde_json::from_value(value).ok()?;
        work.valid().then_some(work)
    }
}

/// Run the enrolled Windows foreground runner.
pub async fn run(dir: PathBuf) -> ExitCode {
    if !personal(&dir) {
        return ExitCode::FAILURE;
    }
    let Ok(lock) = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("windows-code.lock"))
    else {
        return ExitCode::FAILURE;
    };
    if lock.try_lock().is_err() {
        return ExitCode::FAILURE;
    }
    loop {
        if let Some(runner) = Runner::open(&dir)
            && let Some(work) = runner.poll().await
        {
            runner.launch(work).await;
        }
        tokio::time::sleep(Duration::from_secs(8)).await;
    }
}

mod process;
mod session;

impl Runner {
    fn permits(&self, work: &ClaimedLaunch) -> bool {
        let p = &work.parameters;
        p.access == Mode::Ask
            && !p.unattended
            && p.session.is_none()
            && p.local_model.is_none()
            && self.credential.expires_at > Utc::now()
            && TokenStore::open(&self.home)
                .load()
                .ok()
                .flatten()
                .is_some_and(|c| {
                    c.hub == self.config.hub && c.token.hash() == self.credential.token.hash()
                })
            && self
                .home
                .read_config()
                .ok()
                .flatten()
                .is_some_and(|c| c.device == self.config.device && c.hub == self.config.hub)
            && targets(&self.home, &self.config).is_some_and(|pairs| {
                pairs
                    .iter()
                    .any(|t| t.project == work.project && t.program == p.program)
            })
    }

    async fn start(
        &self,
        work: &ClaimedLaunch,
        request: &DispatchRequest,
    ) -> Option<process::Provider> {
        if !self.permits(work) || work.lease.until <= Utc::now() {
            return None;
        }
        let name = super::child_name(work.parameters.folder.to_str()?)?;
        let user = std::env::var_os("USERPROFILE")?;
        let root = policy::real(Path::new(&user))?.join("Anima-Workspaces");
        let path = root.join(name);
        let token = &self.credential.token;
        let Answer::Accepted(prepared) = self.hub.prepare_thread(token, request).await else {
            return None;
        };
        if prepared.stop.is_some() || prepared.lease.until <= Utc::now() {
            return None;
        }
        let before = std::time::Instant::now();
        let Answer::Accepted(DispatchDecision::Authorized { grant }) =
            self.hub.authorize_thread(token, request).await
        else {
            return None;
        };
        let valid = || {
            !grant.authorization.is_nil()
                && (1..=10000).contains(&grant.remaining_ms)
                && before.elapsed() < Duration::from_millis(grant.remaining_ms)
                && Utc::now() < grant.valid_until
                && Utc::now() < prepared.lease.until
        };
        if !valid() || !self.permits(work) {
            return None;
        }
        let exe = program(&self.home, work.parameters.program)?;
        // The launch is durable before any effect. A repeated claim cannot spawn twice.
        let mark = self.home.dir().join(format!("launch-{}", request.launch));
        let file = anima_windows::files::create_new(&mark).ok()?;
        file.sync_all().ok()?;
        std::fs::create_dir(&path).ok()?;
        if !private_file::folder_private(&path).ok()?
            || path.canonicalize().ok()? != path
            || !valid()
            || !self.permits(work)
        {
            return None;
        }
        process::Provider::spawn(exe, path, work.parameters.program, request.runner)
    }

    async fn launch(&self, work: ClaimedLaunch) {
        let request = DispatchRequest {
            device: self.config.device,
            launch: work.parameters.launch,
            work: work.id,
            attempt: work.attempt,
            runner: Uuid::now_v7(),
        };
        let provider = self.start(&work, &request).await;
        let outcome = if provider.is_some() {
            EvidenceOutcome::Created {
                thread: request.runner,
                cause: (),
                publication: None,
            }
        } else {
            EvidenceOutcome::NotCreated {
                cause: NotCreated::Refused,
            }
        };
        let evidence = Evidence {
            device: request.device,
            launch: request.launch,
            work: request.work,
            attempt: request.attempt,
            outcome,
        };
        for delay in [0, 1, 3] {
            tokio::time::sleep(Duration::from_secs(delay)).await;
            if let Answer::Accepted(receipt) = self
                .hub
                .thread_launch_evidence(&self.credential.token, &evidence)
                .await
            {
                if let Some(provider) = provider
                    && receipt.launch == request.launch
                    && receipt.state == "started"
                    && receipt.cause.is_none()
                    && matches!(
                        (receipt.binding.as_str(), receipt.thread),
                        ("waiting", None) | ("bound", Some(_))
                    )
                    && self.permits(&work)
                {
                    session::serve(self, &work, request, provider).await;
                }
                return;
            }
        }
    }
}
