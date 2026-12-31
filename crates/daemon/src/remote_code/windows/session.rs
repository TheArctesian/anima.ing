//! One supervised Windows job. A dropped session ends its entire process tree.
use super::{
    Answer, ClaimedLaunch, DispatchRequest, Duration, Program, Runner, Utc, Uuid, process::Provider,
};
use crate::remote_code::command::{
    self, Cause, Delivered, Payload, Receipt, ReceiptOutcome, Target,
};
use agent_threads::{
    control::Change,
    drive::{DriveEvent, Request},
};
use daemon_core::wire::ThreadSummary;
use std::collections::BTreeMap;
mod files;
mod publication;
struct Session {
    account: Uuid,
    process: Provider,
    summary: ThreadSummary,
    open: BTreeMap<Uuid, Request>,
    seq: i64,
    busy: bool,
    sent: BTreeMap<command::CommandId, ReceiptOutcome>,
    folder: std::path::PathBuf,
}
impl Session {
    async fn apply(&mut self, c: Delivered) -> Result<Option<Change>, Cause> {
        match c.payload {
            Payload::Prompt { prompt, files } => {
                if self.busy || !self.open.is_empty() {
                    return Err(Cause::Busy);
                }
                let value = files::prepare(&self.folder, &prompt, files, &c.parts)
                    .ok_or(Cause::FilesUnavailable)?;
                self.process
                    .prompt(&value, self.seq + 10)
                    .await
                    .ok_or(Cause::ThreadEnded)?;
                self.busy = true;
                Ok(Some(Change::Prompt {
                    images: value.images(),
                    files: value.attachments.iter().map(|a| a.name.clone()).collect(),
                    text: value.text,
                    source: "remote".into(),
                }))
            }
            Payload::Answer {
                process,
                revision,
                request,
                answer,
            } => {
                self.offer()
                    .answer((&process, revision, &request), &answer)?;
                let key = Uuid::parse_str(&request).map_err(|_| Cause::RequestUnknown)?;
                let asked = self.open.get(&key).ok_or(Cause::RequestUnknown)?;
                let reply = answer.for_program(asked).ok_or(Cause::InvalidAnswer)?;
                self.process
                    .answer(asked, &reply)
                    .await
                    .ok_or(Cause::ThreadEnded)?;
                self.open.remove(&key);
                Ok(Some(Change::Closed {
                    request: key,
                    why: "answered".into(),
                }))
            }
            Payload::Stop {
                target: Target::End { process },
            } if process == self.summary.runner_id.to_string() => {
                self.process.stop();
                self.summary.state = "stopped".into();
                Ok(None)
            }
            Payload::Stop { .. } | Payload::StopTree => Err(Cause::TargetStale),
        }
    }
    async fn command(&mut self, r: &Runner, d: &DispatchRequest, c: Delivered) -> Option<()> {
        if c.owner.device != d.device
            || c.owner.account != self.account
            || c.thread != d.runner
            || c.launch != d.launch
        {
            return Some(());
        }
        let id = c.id.clone();
        let mut update = None;
        let outcome = if let Some(saved) = self.sent.get(&id) {
            *saved
        } else {
            if self.sent.len() >= 4096 {
                return None;
            }
            let outcome = match self.apply(c).await {
                Ok(change) => {
                    update = change;
                    ReceiptOutcome::Recorded { cause: () }
                }
                Err(Cause::ThreadEnded) => return None,
                Err(cause) => ReceiptOutcome::Refused { cause },
            };
            self.sent.insert(id.clone(), outcome);
            outcome
        };
        let _ = r
            .hub
            .report_thread_command(&r.credential.token, &Receipt { id, outcome })
            .await;
        if let Some(change) = update {
            self.publish(r, d, change).await?;
        }
        (self.summary.state != "stopped").then_some(())
    }
}
pub(super) async fn serve(
    r: &Runner,
    w: &ClaimedLaunch,
    d: DispatchRequest,
    mut provider: Provider,
) -> Option<()> {
    let now = Utc::now();
    let summary = ThreadSummary {
        runner_id: d.runner,
        program: if w.parameters.program == Program::Codex {
            "codex"
        } else {
            "claude_code"
        }
        .into(),
        title: w
            .parameters
            .folder
            .file_name()?
            .to_str()?
            .chars()
            .take(80)
            .collect(),
        started_at: now,
        activity_at: now,
        revision: 1,
        state: "starting".into(),
        repository: None,
        prompted_at: None,
        marks: None,
    };
    tokio::time::timeout(Duration::from_secs(30), provider.ready())
        .await
        .ok()??;
    let mut s = Session {
        folder: provider.folder.clone(),
        account: w.parameters.account,
        process: provider,
        summary,
        open: BTreeMap::new(),
        seq: 0,
        busy: false,
        sent: BTreeMap::new(),
    };
    let state = |state| Change::Said {
        event: DriveEvent::State { state },
    };
    s.publish(r, &d, state(agent_threads::drive::ProgramState::Idle))
        .await?;
    s.listen(r, w, &d).await
}
impl Session {
    fn change(&mut self, event: DriveEvent) -> Option<Change> {
        match event {
            DriveEvent::Request(detail) => {
                if self.open.len() >= 16 {
                    return None;
                }
                let request = Uuid::now_v7();
                self.open.insert(request, detail.clone());
                return Some(Change::Asked { request, detail });
            }
            DriveEvent::RequestClosed { ref id } => {
                if let Some((&request, _)) = self.open.iter().find(|(_, req)| req.id == *id) {
                    self.open.remove(&request);
                    return Some(Change::Closed {
                        request,
                        why: "closed".into(),
                    });
                }
            }
            DriveEvent::TurnEnded { .. } => {
                self.open.clear();
                self.busy = false;
            }
            DriveEvent::TurnStarted { .. } => self.busy = true,
            _ => {}
        }
        Some(Change::Said { event })
    }
    async fn batch(
        &mut self,
        r: &Runner,
        d: &DispatchRequest,
        commands: Vec<Delivered>,
    ) -> Option<()> {
        for c in commands {
            self.command(r, d, c).await?;
        }
        Some(())
    }
    async fn listen(&mut self, r: &Runner, w: &ClaimedLaunch, d: &DispatchRequest) -> Option<()> {
        let poll = || r.hub.poll_thread_commands(&r.credential.token, d.device);
        let mut next = Box::pin(poll());
        let mut check = tokio::time::interval(Duration::from_secs(3));
        loop {
            tokio::select! {
                _ = check.tick() => if !r.permits(w) {return None;},
                batch = &mut next => {
                    if !r.permits(w){return None;}
                    match batch {
                        Answer::Accepted(commands) => if self.batch(r,d,commands).await.is_none() { break; },
                        Answer::Refused(_) => return None,
                        Answer::Failed(_) => tokio::time::sleep(Duration::from_secs(2)).await,
                    }
                    next=Box::pin(poll());
                },
                message = self.process.events.recv() => {
                    let Some(event)=message else {break;};
                    let change=self.change(event)?;
                    self.publish(r,d,change).await?;
                }
            }
        }
        self.end(r, d).await
    }
}
impl Session {
    async fn end(&mut self, r: &Runner, d: &DispatchRequest) -> Option<()> {
        self.summary.state = "stopped".into();
        self.publish(
            r,
            d,
            Change::Said {
                event: DriveEvent::State {
                    state: agent_threads::drive::ProgramState::Idle,
                },
            },
        )
        .await
    }
}
