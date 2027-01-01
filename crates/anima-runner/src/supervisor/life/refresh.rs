//! The refresh of a sign-in (K12 Section 8.2, task TH218). A program can refresh its tokens during
//! a run and write a new login file in the home. Each [`REFRESH_EVERY`] while the run lives, and
//! once at its end before the clean-up, the supervisor reads the login file through the helper
//! `read-sign-in` as the run user, checks it again, and sends `refresh` once for each change, with
//! the revision that the run holds; a `kept` answer gives the run the new revision, so a vendor
//! that replaces its refresh token at each refresh leaves the hub with the live one. One refresh
//! of a run waits for its answer at a time; the read at the end waits for that answer first and
//! is marked `last`. The run sends no more after a `forgetSignIn` of its revision or a `stale` or
//! `refused` answer.
//!
//! The supervisor keeps only the SHA-256 of the last bytes, never the bytes; the bytes leave its
//! memory when the frame is written. No log names the file or its content (LOG-007).

use std::{future::Future, path::Path, process::Stdio, time::Duration};

use anima_runner_channel::{
    message::{
        Program,
        from_hub::Git,
        from_runner::{FromRunner, Refresh},
    },
    secret::{self, SIGN_IN_LARGEST},
};
use sha2::{Digest as _, Sha256};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    sync::mpsc,
    time::{Instant, MissedTickBehavior, interval_at, sleep, timeout},
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::Life;
use crate::{children::Children, privilege::Identity};

/// How often a living run's login file is read (OD-THR156).
pub const REFRESH_EVERY: Duration = Duration::from_mins(5);
/// The longest read of a login file: the helper runs as the run user, which a run can stop.
const READ_LIMIT: Duration = Duration::from_secs(10);
/// How often the read at the end looks for the answer to the refresh before it.
const ANSWER_POLL: Duration = Duration::from_millis(50);

/// The login file of one run, and the digest of the bytes that the run got or last sent.
pub struct Watch {
    pub run: Uuid,
    pub program: Program,
    pub user: Identity,
    /// The name of the home in `/runs`.
    pub home: String,
    pub last: [u8; 32],
    /// Whether the program can refresh the sign-in: not an API key (THR-344).
    pub refreshes: bool,
    /// The new git tokens of the run (K12 Section 7.4).
    pub renewals: mpsc::Receiver<Git>,
}

/// The SHA-256 of a sign-in.
#[must_use]
pub fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

impl Life {
    /// Runs `work` and reads the login file of `watch` each [`Life::refresh_every`] meanwhile.
    pub(super) async fn watching<T>(&self, watch: &mut Watch, work: impl Future<Output = T>) -> T {
        tokio::pin!(work);
        let first = Instant::now() + self.refresh_every;
        let mut tick = interval_at(first, self.refresh_every);
        tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                done = &mut work => return done,
                _ = tick.tick() => self.look(watch, false).await,
                Some(git) = watch.renewals.recv() => self.renewed(watch, git).await,
            }
        }
    }

    /// Reads the login file and sends `refresh` when its bytes changed, the hub still takes a
    /// refresh of the run and answered the one before. The `last` read, at the end of the run,
    /// first waits for that answer (at most [`super::super::runs::ANSWER_WAIT`]).
    pub(super) async fn look(&self, watch: &mut Watch, last: bool) {
        if !watch.refreshes {
            return;
        }
        while last && self.record().awaits_answer(watch.run, Instant::now()) {
            sleep(ANSWER_POLL).await;
        }
        if !self.record().refreshes(watch.run) {
            return;
        }
        let Some(bytes) = self.read_sign_in(watch).await else {
            return;
        };
        let now = digest(&bytes);
        if now == watch.last {
            return;
        }
        let Some(sign_in) = secret::SignIn::new(bytes) else {
            return;
        };
        let Some(copy) = self.record().ask_refresh(watch.run, Instant::now()) else {
            return;
        };
        watch.last = now;
        let refresh = Refresh {
            run: watch.run,
            program: watch.program,
            copy,
            sign_in,
            last,
        };
        drop(self.outbound.send(FromRunner::Refresh(refresh)).await);
    }

    /// Writes a new git token. A token that is not written leaves the old one, which GitHub ends
    /// within 10 minutes; the hub sends the next one each minute until then.
    async fn renewed(&self, watch: &Watch, git: Git) {
        if self.renew_token(watch, git).await.is_none() {
            tracing::warn!(cause = "renew_token", "runner.git");
        }
    }

    /// Replaces the git token in the home through the helper `renew-token`, as the run user, with
    /// the token through a pipe (K12 Sections 7.1 and 7.4). The token leaves this memory when the
    /// pipe is written.
    async fn renew_token(&self, watch: &Watch, git: Git) -> Option<()> {
        let mut command = self.children.helper(watch.user, "renew-token");
        command
            .arg(&self.runs_folder)
            .arg(&watch.home)
            .stdin(Stdio::piped());
        let mut child = command.spawn().ok()?;
        let mut input = child.stdin.take()?;
        let written = input.write_all(git.token.expose().as_bytes()).await;
        drop((input, git));
        written.ok()?;
        let status = timeout(READ_LIMIT, child.wait()).await.ok()?.ok()?;
        status.success().then_some(())
    }

    async fn read_sign_in(&self, watch: &Watch) -> Option<Zeroizing<Vec<u8>>> {
        let place = (watch.user, watch.home.as_str());
        login_file(&self.children, &self.runs_folder, watch.program, place).await
    }
}

/// The login file of `program` in the home `home` of `user`. The bytes that the helper gave are
/// checked again here: the helper runs as that user, so its answer is not trusted (1 byte to
/// 64 KiB, one JSON object).
pub(in crate::supervisor) async fn login_file(
    children: &Children,
    runs: &Path,
    program: Program,
    (user, home): (Identity, &str),
) -> Option<Zeroizing<Vec<u8>>> {
    let mut command = children.helper(user, "read-sign-in");
    command
        .arg(program.as_str())
        .arg(runs)
        .arg(home)
        .stdout(Stdio::piped());
    let mut child = command.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    // Room for one byte over the limit, so the read never grows the buffer into a copy.
    let mut bytes = Zeroizing::new(Vec::with_capacity(SIGN_IN_LARGEST + 64));
    let most = u64::try_from(SIGN_IN_LARGEST + 1).unwrap_or(u64::MAX);
    let read = async {
        (&mut stdout)
            .take(most)
            .read_to_end(&mut bytes)
            .await
            .ok()?;
        child.wait().await.ok()
    };
    let status = timeout(READ_LIMIT, read).await.ok()??;
    let holds = status.success()
        && (1..=SIGN_IN_LARGEST).contains(&bytes.len())
        && secret::one_object(&bytes);
    holds.then_some(bytes)
}
