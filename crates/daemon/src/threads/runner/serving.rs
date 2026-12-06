//! The lifetime of the runner socket and its event loop.

use std::{path::Path, time::Duration};

use agent_threads::{
    control::{Action, Call, Change, Reply, RunState},
    drive::Program,
};
use tokio::sync::mpsc;
use tokio::time::Interval;
use uuid::Uuid;

use super::{
    NotSent, Runner, RunnerError, Step, completed, models, silence, socket, start, thread_mcp,
};
use crate::threads::local_terminal::ScriptCompletion;
use crate::threads::wire;

/// Whether the daemon in `daemon_dir` serves a person, so that it may run agents in the login
/// of that person: never the system unit, which runs as an account of its own (THR-128).
#[must_use]
pub fn serves_a_person(daemon_dir: &Path) -> bool {
    daemon_dir != Path::new(crate::units::plan::SYSTEM_HOME) && !rustix::process::getuid().is_root()
}

enum Ready {
    Holder(wire::Event),
    Call(socket::Incoming),
    Answers(u64, silence::Answers),
    Completed(completed::Completed),
    Script(ScriptCompletion),
    Worktree(Box<start::WorktreeMade>),
    TreeMcp(thread_mcp::Request),
    Look,
    Remote(Box<super::remote_code::Event>),
}

struct Sources {
    incoming: mpsc::Receiver<socket::Incoming>,
    asked: mpsc::Receiver<(u64, silence::Answers)>,
    listed: mpsc::Receiver<(Program, models::Listed)>,
    made: mpsc::Receiver<start::WorktreeMade>,
    look: Interval,
    tick: Interval,
    person: bool,
    remote: mpsc::Receiver<super::remote_code::Event>,
    git_reads: mpsc::Receiver<super::git_reads::Completed>,
}

impl Sources {
    async fn next(&mut self, runner: &mut Runner) -> Ready {
        loop {
            tokio::select! {
                event = runner.link.events.recv() => match event {
                    Some(event) => return Ready::Holder(event),
                    None => runner.reconnect().await,
                },
                Some(call) = self.incoming.recv() => return Ready::Call(call),
                Some(request) = next_tree_request(runner.tree_mcp.as_mut()) => return Ready::TreeMcp(request),
                Some((id, answers)) = self.asked.recv() => return Ready::Answers(id, answers),
                result = completed::next(&mut self.listed, &mut runner.project_creations, &mut self.git_reads) => return Ready::Completed(result),
                Some(result) = runner.terminals.script_completed() => return Ready::Script(result),
                Some(worktree) = self.made.recv() => return Ready::Worktree(Box::new(worktree)),
                _ = self.look.tick() => return Ready::Look,
                Some(event) = super::remote_code::next(&mut self.remote, &mut self.tick), if self.person => return Ready::Remote(Box::new(event)),
            }
        }
    }
}

impl Runner {
    /// Gives a change of a thread its number and sends it to each watcher; a watcher that does
    /// not read is let go (THR-045).
    pub(super) fn publish(&mut self, id: Uuid, change: Change) {
        if matches!(
            change,
            Change::State {
                state: RunState::Stopped,
                ..
            }
        ) {
            self.revoke_tree_mcp(id);
        }
        let Some(thread) = self.threads.get_mut(&id) else {
            return;
        };
        // A row that changed can change the rights of the launcher: a mode, a stop.
        let row = matches!(change, agent_threads::control::Change::State { .. });
        let reply = Reply::Update(Box::new(thread.note(change)));
        self.rights_if(row);
        self.watchers
            .retain(|watcher| socket::tell(watcher, &reply));
    }

    pub(super) async fn apply_own_step(
        &mut self,
        id: Uuid,
        step: Step,
        last_write: Option<u64>,
    ) -> Result<(), NotSent> {
        match step {
            Step::Checkpoint => self.git_turn_ended(id),
            Step::Workspace => self.look_at_workspace(id).await,
            Step::SideChatReady => {
                if !self.side_chat_ready(id).await {
                    return Err(NotSent::Held);
                }
            }
            step => self.own_step(id, step, last_write),
        }
        Ok(())
    }

    /// What the runner looks at every ten seconds: the silent starts, the old files of prompts,
    /// an older holder, and the records of the Git engine.
    async fn look_around(&mut self) {
        self.end_the_silent().await;
        self.advance_child_reports(chrono::Utc::now()).await;
        self.attached.expire(std::time::Instant::now());
        self.replace_older_holder().await;
        self.git_touch();
    }

    pub(super) async fn listen_and_cleanup(
        &mut self,
        stop: impl Future<Output = ()>,
    ) -> Result<(), RunnerError> {
        let outcome = self.listen(stop).await;
        self.terminals.shutdown().await;
        outcome
    }

    pub(super) async fn listen(
        &mut self,
        stop: impl Future<Output = ()>,
    ) -> Result<(), RunnerError> {
        let listener = socket::bind(&self.dir)?;
        let owner = socket::bind_owner()?;
        self.tree_mcp = self.open_tree_mcp(owner.is_none());
        self.serve(listener, owner, stop).await;
        self.tree_mcp = None;
        self.project_creations.shutdown().await;
        if let Err(error) = std::fs::remove_file(self.dir.join(agent_threads::control::SOCKET)) {
            tracing::warn!(%error, "the socket of the runner was not removed");
        }
        self.save();
        Ok(())
    }

    /// The loop of the runner: the holder, the clients, and the stop.
    async fn serve(
        &mut self,
        listener: tokio::net::UnixListener,
        owner: Option<tokio::net::UnixListener>,
        stop: impl Future<Output = ()>,
    ) {
        let (sender, incoming) = mpsc::channel(256);
        let person = owner.is_none();
        let mut accepting = accept_connections(&self.dir, listener, owner, sender);
        tokio::pin!(stop);
        let mut tick = tokio::time::interval(Duration::from_secs(10));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut sources = Sources {
            person,
            tick,
            remote: self.remote.open(),
            git_reads: self.git_reads.receive.take().expect("one serve loop"),
            incoming,
            asked: self.asks.receiver.take().expect("one serve loop"),
            listed: self.model_asks.receiver.take().expect("one serve loop"),
            made: self.asks.made.take().expect("one serve loop"),
            look: tokio::time::interval(Duration::from_secs(10)),
        };
        loop {
            let ready = tokio::select! {
                biased;
                () = &mut stop => break,
                ready = sources.next(self) => ready,
            };
            // Stop is checked before taking another event. Once taken, a handler finishes.
            match ready {
                Ready::Holder(event) => self.holder_event(event).await,
                Ready::Call(call) => self.incoming(call).await,
                Ready::Answers(id, answers) => self.asked(id, answers).await,
                Ready::Completed(result) => self.completed(result),
                Ready::Script(result) => self.record_script_completion(&result),
                Ready::Worktree(worktree) => self.worktree_made(*worktree).await,
                Ready::TreeMcp(request) => self.answer_tree_mcp(request).await,
                Ready::Look => self.look_around().await,
                Ready::Remote(event) => self.remote_event(*event).await,
            }
        }
        accepting.abort_all();
    }
    async fn incoming(&mut self, incoming: socket::Incoming) {
        match incoming {
            socket::Incoming {
                call:
                    Call {
                        id,
                        action: Action::GitRead(request),
                    },
                client,
                git_peer,
                ..
            } => {
                self.git_read(client.reply_to(id), git_peer, request);
            }
            other => self.call(other).await,
        }
    }
}

async fn next_tree_request(broker: Option<&mut thread_mcp::Broker>) -> Option<thread_mcp::Request> {
    match broker {
        Some(broker) => broker.next().await,
        None => std::future::pending().await,
    }
}

fn accept_connections(
    dir: &std::path::Path,
    listener: tokio::net::UnixListener,
    owner: Option<tokio::net::UnixListener>,
    sender: mpsc::Sender<socket::Incoming>,
) -> tokio::task::JoinSet<()> {
    let mut tasks = tokio::task::JoinSet::new();
    // Managed workspaces have no local human client. Even a process outside
    // the holder ancestry receives only agent permissions on runner.sock.
    let local_authority = if owner.is_some() {
        socket::Authority::WorkspaceAgent
    } else {
        socket::Authority::Local
    };
    if let Some(listener) = owner {
        tasks.spawn(socket::accept(
            listener,
            sender.clone(),
            dir.to_owned(),
            socket::Authority::RootOwner,
        ));
    }
    tasks.spawn(socket::accept(
        listener,
        sender,
        dir.to_owned(),
        local_authority,
    ));
    tasks
}
#[cfg(test)]
mod tests;
