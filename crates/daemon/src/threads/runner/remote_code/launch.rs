use agent_threads::{
    control::{Change, RunState, USUAL},
    drive::Mode,
};

use crate::{
    hub::answer::Answer,
    remote_code::{
        Store,
        launch::Progress,
        policy::Refusal,
        wire::{DispatchRequest, NotCreated},
    },
    threads::wire::{
        Action,
        remote_code::{Start, ToHolder, ToRunner},
    },
};

use super::{
    super::{
        Runner,
        codex::Codex,
        log::Kind,
        login,
        start::{NewThread, TreeStart},
        thread::Thread,
    },
    Event,
};

/// The source of a line of the runner log for a start of the hub (THR-044).
const HUB: &str = "hub";

/// The word of the refusal of a resume that would leave the folder of Anima writable (THR-041,
/// THR-044, LOG-007): never a folder or a session.
const RESUME_REFUSED: &str = "hub start refused: resume would leave the folder of Anima writable";

impl Runner {
    pub(in crate::threads::runner) async fn remote_holder(&mut self, frame: &str) {
        let Ok(frame) = serde_json::from_str::<ToRunner>(frame) else {
            return;
        };
        match frame {
            ToRunner::Challenge { nonce } if self.remote.holder == super::Holder::Opening => {
                self.remote.holder = super::Holder::Proving;
                self.remote_send(ToHolder::Prove { nonce }).await;
            }
            ToRunner::Ready if self.remote.holder == super::Holder::Proving => {
                self.remote.holder = super::Holder::Ready;
                self.remote.due_claim = None;
            }
            ToRunner::Reserved { request } if self.remote.reserving => {
                self.remote_reserved(request).await;
            }
            ToRunner::Ask { ask } if self.remote.active.as_ref() == Some(ask.request()) => {
                let request = *ask.request();
                let connection = self.remote.connection;
                let home = self.remote_home();
                let Some(sender) = self.remote.events.clone() else {
                    return;
                };
                tokio::spawn(async move {
                    let (credential, result) = match super::polling::enrolled(home).await {
                        Some(delivery) => (
                            Some(delivery.credential_stamp()),
                            delivery.relay(ask.generation(), ask).await,
                        ),
                        None => (None, Answer::Failed(crate::hub::answer::Cause::Unreadable)),
                    };
                    let _ = sender
                        .send(Event::Relay {
                            connection,
                            credential,
                            request,
                            result,
                        })
                        .await;
                });
            }
            ToRunner::Created { request, process } => {
                self.remote_started(request, process).await;
            }
            ToRunner::Pending { request } if self.remote.active == Some(request) => {
                self.remote.active = None;
            }
            ToRunner::Refused => self.remote_refused(),
            _ => {}
        }
    }

    pub(super) async fn remote_reserved(&mut self, request: DispatchRequest) {
        self.remote.reserving = false;
        self.remote.active = Some(request);
        let home = self.remote_home();
        let store = Store::at(&home);
        let Ok(saved) = store.reservation(&request) else {
            return;
        };
        if saved.progress() != Progress::Reserved {
            self.remote.active = None;
            if saved.progress() != Progress::Closed(NotCreated::Refused) {
                self.remote_send(ToHolder::Recover { request }).await;
            }
            return;
        }
        let Some(policy) = self.remote_policy(&home) else {
            self.remote_close(request).await;
            return;
        };
        let candidates = self.remote_targets(&policy);
        let mut access = policy.prepare_launch(saved.project(), saved.parameters(), &candidates);
        if access.is_ok() {
            // The launch goes on when the copy of the program said its version.
            let Some(may_lead) = self.may_lead(&saved) else {
                return;
            };
            access = may_lead.and(access);
        }
        self.remote.refused = access.err().map(|refusal| (request, refusal.word()));
        let start = access
            .ok()
            .and_then(|access| self.remote_order(&saved, access, candidates));
        match start {
            Some(start) if self.written() => {
                self.remote_send(ToHolder::Start(Box::new(start))).await;
            }
            _ => {
                self.remote_close(request).await;
            }
        }
    }

    async fn remote_close(&mut self, request: DispatchRequest) {
        let cause = NotCreated::Refused;
        self.remote_send(ToHolder::Close { request, cause }).await;
    }

    /// Refuses the active launch before its program starts, for the reason that the log then says.
    pub(super) async fn remote_refuse(&mut self, request: DispatchRequest, why: Refusal) {
        self.remote.refused = Some((request, why.word()));
        self.remote_close(request).await;
    }

    fn remote_order(
        &mut self,
        saved: &crate::remote_code::launch::Reservation,
        mode: Mode,
        candidates: Vec<crate::remote_code::policy::Target>,
    ) -> Option<Start> {
        self.may_start(0).ok()?;
        let request = *saved.request();
        if self.remote.live.contains_key(&request.runner) {
            return None;
        }
        if self.threads.remove(&request.runner).is_some() {
            self.rights_now();
        }
        let parameters = saved.parameters();
        let path = login::find(
            parameters.program,
            &self.env,
            login::executable,
            login::trusted,
        )?;
        let new = for_launch(parameters, mode);
        let (mut row, action) = self.prepared(&new, request.runner, &path).ok()?;
        let Action::Start {
            program, mut env, ..
        } = action
        else {
            return None;
        };
        if parameters.shared_source.is_some() {
            self.remote.profiles.get_mut(&parameters.launch)?.bind(
                request.runner,
                parameters.program,
                &mut env,
            )?;
        }
        // The thread continues the session that the hub named and the policy found in the list
        // of this computer (TH209): its row names that session from the start.
        let session = parameters.session.as_ref().map(|id| id.as_str().to_owned());
        row.session = session;
        // THR-041: a resumed Codex thread cannot keep the folder of Anima read-only yet, so the
        // start is refused before the program starts, with a fixed word only.
        let Ok(codex) = Codex::continuing(&row, self.remote_home().dir()) else {
            self.remote.refused = Some((request, RESUME_REFUSED));
            return None;
        };
        let mcp_config = self.lead_config(request.runner, parameters).ok()?;
        self.rights_copy(request.runner, path);
        let mut thread = Thread::new(row, None, codex);
        thread.delegated = parameters.shared_source.map(|_| parameters.launch);
        self.threads.insert(request.runner, thread);
        self.rights_now();
        if self.shared_root(request.runner).is_some() {
            self.threads.remove(&request.runner);
            self.rights_now();
            return None;
        }
        Some(Start {
            request,
            program,
            env,
            mode,
            candidates,
            mcp_config,
        })
    }

    async fn remote_started(
        &mut self,
        request: DispatchRequest,
        process: crate::remote_code::launch::ProcessIdentity,
    ) {
        let runner = request.runner;
        let store = Store::at(&self.remote_home());
        let Ok(saved) = store.reservation(&request) else {
            return;
        };
        if !saved.matches_process(&process) {
            return;
        }
        if self.remote.active == Some(request) {
            self.remote.active = None;
        }
        if self
            .remote
            .live
            .insert(runner, (request, process))
            .is_some()
        {
            return;
        }
        let Some(thread) = self.threads.get_mut(&runner) else {
            return;
        };
        if thread.row.state == RunState::Stopped {
            return;
        }
        let ready = thread.remote_ready();
        if !ready && !self.lead_server(runner, saved.parameters()) {
            self.note_from(HUB, (Kind::Stop, Some(runner)), "a lead with no tools");
            let thread = runner.to_string();
            self.command(Action::Stop { thread }).await;
            return;
        }
        let Some(thread) = self.threads.get_mut(&runner) else {
            return;
        };
        let steps = if ready {
            Vec::new()
        } else {
            thread.begin_remote()
        };
        let row = thread.row.clone();
        self.publish(
            runner,
            Change::State {
                state: row.state,
                row: Box::new(row),
            },
        );
        let _ = self.apply(runner, steps).await;
        self.save();
        self.remote_publish(request);
    }

    fn remote_refused(&mut self) {
        self.remote.reserving = false;
        let said = self.remote.refused.take();
        if let Some(request) = self.remote.active.take() {
            // THR-129: a refused claim leaves a line in the log, with a fixed word only. The
            // holder checks the switch and the folder again at the start, with its own refusal.
            let word = said.filter(|(refused, _)| *refused == request).map_or(
                "hub start refused before the program started",
                |(_, word)| word,
            );
            self.note_from(HUB, (Kind::Refusal, Some(request.runner)), word);
            self.revoke_thread_mcp(request.runner);
            self.remote_evidence(request);
            self.threads.remove(&request.runner);
            self.rights_now();
            self.save();
        }
    }

    pub(super) async fn remote_send(&mut self, frame: ToHolder) {
        if !self.link.current_remote_peer().await {
            self.remote.disconnect();
            return;
        }
        if let Some(action) = frame.action()
            && self.command(action).await.is_none()
        {
            self.remote.reserving = false;
            self.remote.active = None;
        }
    }
}
fn for_launch(parameters: &crate::remote_code::wire::LaunchParameters, mode: Mode) -> NewThread {
    NewThread {
        managed_id: None,
        side_chat: None,
        side_chat_capable: false,
        tree: TreeStart::default(),
        program: parameters.program,
        provider_address: parameters.local_model.clone().map(NewThread::direct),
        folder: parameters.folder.clone(),
        mode,
        model: None,
        effort: None,
        speed: None,
        prompt: String::new(),
        program_path: None,
        draft: None,
        attachments: Vec::new(),
        worktree: None,
        // The sessions that the hub can name are those of the usual folders (K8 Section 4):
        // a resumed one runs there; a new one runs with the default profile (R-784).
        profile: parameters.session.as_ref().map(|_| USUAL.to_owned()),
        again: None,
    }
}
