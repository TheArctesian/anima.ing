//! The lifetime of the runner socket and its event loop.

use std::time::Duration;

use agent_threads::{
    control::{Action, Call, Change, Reply, RunState},
    drive::{DriveEvent, Program},
    lead::LeadCall,
    tree::TreeCall,
};
use tokio::sync::mpsc;
use tokio::time::Interval;
use uuid::Uuid;

use super::{
    NotSent, Runner, RunnerError, Step, accounts, completed, models, silence, socket, start,
    thread_mcp,
};
use crate::threads::wire;

enum Ready {
    Holder(wire::Event),
    Call(socket::Incoming),
    Answers(u64, silence::Answers),
    Completed(completed::Completed),
    Worktree(Box<start::WorktreeMade>),
    TreeMcp(thread_mcp::Request<TreeCall>),
    LeadMcp(thread_mcp::Request<LeadCall>),
    Checked(super::tree_tools::Checked),
    Look,
    Remote(Box<super::remote_code::Event>),
}

struct Sources {
    incoming: mpsc::Receiver<socket::Incoming>,
    asked: mpsc::Receiver<(u64, silence::Answers)>,
    listed: mpsc::Receiver<(Program, models::Listed)>,
    accounted: mpsc::Receiver<accounts::Answered>,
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
                Some(request) = next_request(runner.tree.broker.as_mut()) => return Ready::TreeMcp(request),
                Some(request) = next_request(runner.remote.lead.broker.as_mut()) => return Ready::LeadMcp(request),
                Some(checked) = runner.tree.checks_done.recv() => return Ready::Checked(checked),
                Some((id, answers)) = self.asked.recv() => return Ready::Answers(id, answers),
                result = completed::next(&mut self.listed, &mut self.accounted, &mut runner.project_creations, &mut self.git_reads) => return Ready::Completed(result),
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
            self.revoke_thread_mcp(id);
        }
        let Some(thread) = self.threads.get_mut(&id) else {
            return;
        };
        // A row that changed can change the rights of the launcher: a mode, a stop.
        let row = matches!(change, agent_threads::control::Change::State { .. });
        let turn_ended = matches!(
            change,
            Change::Said {
                event: DriveEvent::TurnEnded { .. }
            }
        );
        let update = thread.note(change);
        super::record::transcript::capture(&self.dir, &thread.row, &update);
        let reply = Reply::Update(Box::new(update));
        self.rights_if(row);
        self.watchers
            .retain(|watcher| socket::tell(watcher, &reply));
        if turn_ended {
            // The count of the turns and the report of a child (THR-068, TH84).
            self.turn_ended_in_tree(id, chrono::Utc::now());
        }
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

    #[cfg(target_os = "linux")]
    async fn stop_expired(&mut self, expired: &[Program]) {
        if expired.is_empty() {
            return;
        }
        let ids: Vec<_> = self
            .threads
            .values()
            .filter(|t| {
                t.shared_provider
                    && t.row.state != RunState::Stopped
                    && expired.contains(&t.program())
            })
            .map(|t| t.row.id)
            .collect();
        for id in ids {
            let (back, _receiver) = socket::internal_caller();
            // No person asked for this end: the sign-in of the program is gone.
            if self.stop(id, back).await.is_ok()
                && let Some(thread) = self.threads.get_mut(&id)
            {
                thread.row.end = Some(agent_threads::control::ProgramEnd::Error);
            }
        }
    }

    /// Ends each thread that is still starting after [`super::silence::FIRST_ANSWER`]; its end
    /// says which program at which path said nothing (TH97).
    pub(super) async fn end_the_silent(&mut self) {
        self.expire_side_chats().await;
        let threads: Vec<_> = self
            .threads
            .values()
            .map(|thread| (thread.row.id, thread.row.state, thread.row.started))
            .collect();
        for id in self.silence.overdue(&threads, chrono::Utc::now()) {
            let stop = wire::Action::Stop {
                thread: id.to_string(),
            };
            if self.command(stop).await.is_some() {
                self.note(super::log::Kind::Stop, Some(id), "no first answer");
            }
        }
    }

    /// What the runner looks at every ten seconds: the silent starts, the old files of prompts,
    /// an older holder, and the records of the Git engine.
    async fn look_around(&mut self) {
        self.end_the_silent().await;
        #[cfg(target_os = "linux")]
        self.stop_expired(&crate::workspace_auth::expire()).await;
        self.attached.expire(std::time::Instant::now());
        super::record::transcript::prune(&self.dir, &mut self.threads);
        self.replace_older_holder().await;
        self.git_touch();
    }

    pub(super) async fn listen(
        &mut self,
        owner: Option<tokio::net::UnixListener>,
        stop: impl Future<Output = ()>,
    ) -> Result<(), RunnerError> {
        let listener = socket::bind(&self.dir)?;
        self.tree.broker = self.open_broker(&thread_mcp::TREE, owner.is_none());
        self.remote.lead.broker = self.open_broker(&thread_mcp::LEAD, owner.is_none());
        self.serve(listener, owner, stop).await;
        self.tree.broker = None;
        self.remote.lead.close();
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
        if person {
            self.clean_abandoned_profiles();
        }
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
            accounted: self.account_asks.receiver.take().expect("one serve loop"),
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
                Ready::Worktree(worktree) => self.worktree_made(*worktree).await,
                Ready::TreeMcp(request) => self.answer_tree_mcp(request).await,
                Ready::LeadMcp(request) => self.answer_lead_mcp(request),
                Ready::Checked(checked) => self.report_checked(checked),
                Ready::Look => self.look_around().await,
                Ready::Remote(event) => self.remote_event(*event).await,
            }
            // A report is checked, and a letter goes when its thread is ready, after whatever
            // changed (THR-068, THR-201).
            self.check_due_reports();
            self.deliver_letters().await;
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

async fn next_request<C: Send + 'static>(
    broker: Option<&mut thread_mcp::Broker<C>>,
) -> Option<thread_mcp::Request<C>> {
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
pub(super) mod tests;
