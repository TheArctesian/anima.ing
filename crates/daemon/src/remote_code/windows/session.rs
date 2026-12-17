//! One supervised Windows job. A dropped session ends its entire process tree.
use super::{
    Answer, ClaimedLaunch, DispatchRequest, Duration, Program, Runner, Utc, Uuid, process::Provider,
};
use crate::remote_code::{
    command::{self, Action, Cause, Delivered, Offer, Payload, Receipt, ReceiptOutcome, Target},
    wire::ControlUpload,
};
use agent_threads::{
    control::Change,
    drive::{DriveEvent, Request},
};
use daemon_core::wire::{ThreadEntry, ThreadSummary, ThreadUpload};
use std::collections::BTreeMap;
mod files;
struct Session {
    process: Provider,
    summary: ThreadSummary,
    open: BTreeMap<Uuid, Request>,
    seq: i64,
    busy: bool,
    sent: BTreeMap<command::CommandId, ReceiptOutcome>,
    folder: std::path::PathBuf,
}
impl Session {
    fn offer(&self) -> Offer {
        let process = self.summary.runner_id.to_string();
        let mut actions = vec![Action::Stop];
        if !self.busy && self.open.is_empty() {
            actions.push(Action::Prompt);
        }
        let requests: Vec<_> = self
            .open
            .iter()
            .filter_map(|(id, r)| command::provider::request(*id, r))
            .collect();
        if !requests.is_empty() {
            actions.push(Action::Answer);
        }
        Offer {
            process: process.clone(),
            revision: self.summary.revision.unsigned_abs(),
            actions,
            stop_targets: vec![Target::End { process }],
            requests,
        }
    }
    async fn publish(&mut self, r: &Runner, d: &DispatchRequest, change: Change) -> Option<()> {
        let Some(content) = crate::runtime::thread_content::content(change) else {
            return Some(());
        };
        self.seq += 1;
        self.summary.revision += 1;
        self.summary.activity_at = Utc::now();
        if self.summary.state != "stopped" {
            self.summary.state = if !self.open.is_empty() {
                "needs_you"
            } else if self.busy {
                "working"
            } else {
                "idle"
            }
            .into();
        }
        let upload = ThreadUpload {
            device: d.device,
            summary: self.summary.clone(),
            entries: vec![ThreadEntry {
                sequence: self.seq,
                content,
            }],
        };
        for delay in [0, 1, 3] {
            tokio::time::sleep(Duration::from_secs(delay)).await;
            if let Answer::Accepted(receipt) =
                r.hub.upload_thread(&r.credential.token, &upload).await
                && receipt.last_sequence >= self.seq
            {
                if self.summary.state == "stopped" {
                    return Some(());
                }
                let offer = self.offer();
                let control = ControlUpload {
                    device: d.device,
                    launch: d.launch,
                    runner: d.runner,
                    offer: &offer,
                };
                if matches!(
                    r.hub
                        .upload_thread_control(&r.credential.token, &control)
                        .await,
                    Answer::Accepted(())
                ) {
                    return Some(());
                }
            }
        }
        None
    }
    async fn apply(&mut self, c: Delivered) -> Result<Option<Change>, Cause> {
        match c.payload {
            Payload::Prompt { prompt, files } => {
                if self.busy || !self.open.is_empty() {
                    return Err(Cause::Busy);
                }
                let value = files::prepare(&self.folder, prompt, files, &c.parts)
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
                let reply =
                    command::provider::selected(asked, &answer).ok_or(Cause::InvalidAnswer)?;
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
                self.summary.state = "stopped".into();
                Ok(None)
            }
            Payload::Stop { .. } => Err(Cause::TargetStale),
        }
    }
    async fn command(
        &mut self,
        r: &Runner,
        w: &ClaimedLaunch,
        d: &DispatchRequest,
        c: Delivered,
    ) -> Option<()> {
        if c.owner.device != d.device
            || c.owner.account != w.parameters.account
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
    };
    tokio::time::timeout(Duration::from_secs(30), provider.ready())
        .await
        .ok()??;
    let mut s = Session {
        folder: provider.folder.clone(),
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
    let poll = || r.hub.poll_thread_commands(&r.credential.token, d.device);
    let mut next = Box::pin(poll());
    let mut check = tokio::time::interval(Duration::from_secs(3));
    loop {
        tokio::select! {
            _=check.tick()=>if !r.permits(w){return None;},
            batch=&mut next=>{
                if let Answer::Accepted(commands)=batch{
                    for c in commands{
                        if !r.permits(w){return None;}
                        if s.command(r,w,&d,c).await.is_none(){return s.end(r,&d).await;}
                    }
                }else{tokio::time::sleep(Duration::from_secs(2)).await;}
                next=Box::pin(poll());
            },
            message=s.process.events.recv()=>{
                let Some(event)=message else{break;};
                if !r.permits(w){return None;}
                if let DriveEvent::Request(detail)=event {
                    if s.open.len()>=16{return None;}
                    let request=Uuid::now_v7();
                    s.open.insert(request,detail.clone());
                    s.publish(r,&d,Change::Asked{request,detail}).await?;
                    continue;
                }
                match &event{
                    DriveEvent::RequestClosed{id}=>s.open.retain(|_,req|req.id!=*id),
                    DriveEvent::TurnEnded{..}=>{s.open.clear();s.busy=false;}
                    DriveEvent::TurnStarted{..}=>s.busy=true,
                    _=>{}
                }
                s.publish(r,&d,Change::Said{event}).await?;
            }
        }
    }
    s.end(r, &d).await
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
