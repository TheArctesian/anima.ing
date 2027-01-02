//! The start of a child and the stop of a thread below (THR-068 to THR-072): a child has the
//! reach of its parent and never more, starts only on this machine, and is recorded with the
//! thread that started it. A start or a stop that the runner refuses is shown on the thread that
//! asked for it.

use agent_threads::control::{Change, Guidance, Outcome, ProviderAddress, Reply};
use std::path::Path;

use agent_threads::drive::{DriveEvent, Mode, Program};
use agent_threads::tree::{FORM, Place, TreeCall, within};
use serde_json::json;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

use super::{Answer, OUTSIDE, SOURCE};
use crate::threads::runner::calls::refusal_word;
use crate::threads::runner::log::Kind;
use crate::threads::runner::start::{NewThread, NewWorktree, TreeStart};
use crate::threads::runner::{Runner, socket};
use crate::threads::thread_mcp;

impl Runner {
    /// Starts a child of `actor` with the brief of `start`, and answers when the runner started
    /// its program or refused it.
    pub(super) async fn start_child(
        &mut self,
        actor: Uuid,
        start: TreeCall,
        answer: oneshot::Sender<thread_mcp::Answer>,
    ) {
        let new = match self.child_of(actor, &start) {
            Ok(new) => new,
            Err(Stop::AtLimit(limit)) => {
                let _ = answer.send(self.wait_at_limit(actor, &start, limit));
                return;
            }
            Err(Stop::Refused(words)) => {
                self.show_refused(actor, &words);
                let _ = answer.send(Err(words));
                return;
            }
        };
        let (back, frames) = socket::internal_caller();
        if let Err(why) = self.start(new, back).await {
            let words = format!("The runner refused the start: {}.", refusal_word(&why));
            self.show_refused(actor, &words);
            let _ = answer.send(Err(words));
            return;
        }
        self.note_from(
            SOURCE,
            (Kind::Start, Some(actor)),
            "an agent started a child",
        );
        tokio::spawn(answer_started(frames, answer));
    }

    /// The new thread of a start of `actor`, checked against its reach (THR-070), the soft
    /// limits of its tree (THR-114) and the hold of its tree (THR-110). Its brief ends with the
    /// form of its report (THR-068).
    fn child_of(&mut self, actor: Uuid, start: &TreeCall) -> Result<NewThread, Stop> {
        let TreeCall::Start {
            brief,
            program,
            model,
            mode,
            place,
            machine,
            done,
        } = start
        else {
            return Err(Stop::Refused(OUTSIDE.to_owned()));
        };
        let (program, model) = (*program, model.clone());
        let parent = &self
            .threads
            .get(&actor)
            .ok_or(Stop::Refused(OUTSIDE.to_owned()))?
            .row;
        let (provider_address, model) = child_route(
            parent.provider_address.as_ref(),
            parent.program,
            program,
            model,
        )?;
        let mode = mode.unwrap_or(parent.mode);
        let folder = child_folder((parent.mode, &parent.folder), place)?;
        self.may_start_child(actor, (program, mode, &folder), machine.as_deref())?;
        let prompt = child_prompt(brief, done);
        Ok(NewThread {
            managed_id: None,
            side_chat: None,
            side_chat_capable: false,
            tree: TreeStart {
                parent: Some(actor),
                mcp_config: None,
                done: done.clone(),
            },
            program,
            provider_address,
            folder,
            mode,
            model,
            effort: None,
            speed: None,
            prompt,
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: matches!(place, Place::Worktree).then_some(NewWorktree { base: None }),
            profile: None,
            again: None,
        })
    }

    /// Whether `actor` may start a child of `program` in `mode` in `folder`: its tree is not
    /// held (THR-110), the child has no more reach than its parent (THR-070), the tree stays in
    /// its soft limits (THR-114) and in its rate of turns.
    fn may_start_child(
        &mut self,
        actor: Uuid,
        (program, mode, folder): (Program, Mode, &Path),
        machine: Option<&str>,
    ) -> Result<(), Stop> {
        let forest = self.forest();
        let root = forest.root(actor);
        if let Some(held) = self.tree_hold(root) {
            return Err(Stop::Refused(format!(
                "This tree waits for the person: {held}."
            )));
        }
        let parent = &self
            .threads
            .get(&actor)
            .ok_or(Stop::Refused(OUTSIDE.to_owned()))?
            .row;
        within(
            (parent.mode, &real(&parent.folder)),
            (mode, folder),
            machine,
        )
        .map_err(|wider| Stop::Refused(format!("Refused: {wider}.")))?;
        if !program.holds(mode) {
            return Err(Stop::Refused(program.acp().map_or_else(
                || {
                    "Refused: Codex has no plan mode; choose a different mode or Claude Code."
                        .to_owned()
                },
                |agent| {
                    format!(
                        "Refused: {} cannot hold this mode; choose a different mode.",
                        agent.name
                    )
                },
            )));
        }
        let depth = forest.depth(actor) + 1;
        if let Some(limit) =
            self.limits
                .passed_by(depth, forest.children(actor).len(), self.counted())
        {
            return Err(Stop::AtLimit(limit));
        }
        self.tree
            .rates
            .turn(root, chrono::Utc::now())
            .map_err(|over| {
                let words = over.to_string();
                self.hold_tree(root, &words, None);
                Stop::Refused(format!("This tree waits for the person: {words}."))
            })
    }

    /// Stops `thread`, a thread below `actor`. The children of that thread keep running, and a
    /// letter to it waits for the person (THR-201).
    pub(super) async fn stop_below(&mut self, actor: Uuid, thread: Uuid) -> Answer {
        if !self.forest().below(actor, thread) {
            return Err(OUTSIDE.to_owned());
        }
        let (back, _frames) = socket::internal_caller();
        self.stop(thread, back)
            .await
            .map_err(|why| format!("The runner refused the stop: {}.", refusal_word(&why)))?;
        self.note_from(
            SOURCE,
            (Kind::Stop, Some(thread)),
            "stopped by the agent of a thread above it",
        );
        Ok(json!({ "thread": thread, "state": "stopping" }))
    }

    /// The person sees each refused start or stop on the thread that asked for it (THR-070).
    fn show_refused(&mut self, actor: Uuid, words: &str) {
        let event = DriveEvent::Notice {
            text: format!("Anima refused a call of this agent to a tool of its tree. {words}"),
        };
        self.publish(actor, Change::Said { event });
    }
}

fn child_prompt(brief: &str, done: &[agent_threads::tree::DoneCheck]) -> String {
    let checks: String = done.iter().fold(String::new(), |mut lines, check| {
        lines.push_str("\n- ");
        lines.push_str(&check.words());
        lines
    });
    if checks.is_empty() {
        format!("{}\n\n{FORM}", agent_threads::tree::clean(brief))
    } else {
        format!(
            "{}\n\n{FORM}\nAnima says that you are done only when each of these passes:{checks}",
            agent_threads::tree::clean(brief)
        )
    }
}

/// Only a direct child may pass a model argument to the program. Compare the
/// requested local model with the actual route, even if a display label changed.
/// The shared reach check rejects requests for another machine.
fn child_route(
    route: Option<&ProviderAddress>,
    parent: Program,
    program: Program,
    requested: Option<String>,
) -> Result<(Option<ProviderAddress>, Option<String>), Stop> {
    match route {
        None => Ok((None, requested)),
        Some(ProviderAddress::Local { model, .. })
            if program == parent && requested.as_ref().is_none_or(|name| name == model) =>
        {
            Ok((route.cloned(), None))
        }
        Some(ProviderAddress::Local { .. }) => Err(Stop::Refused(
            "A local child must use the parent program and model.".into(),
        )),
        Some(ProviderAddress::Relay) => Err(Stop::Refused(OUTSIDE.to_owned())),
    }
}

/// The words of a refusal of a child in a folder whose project files make its program run
/// things with no question: its parent may change those files with no question (THR-070).
const PROJECT_FILES: &str = "Refused: the project files of that folder (.claude/settings.json, .claude/settings.local.json or .mcp.json) make the program run hooks, servers or allowed commands with no question, which is more than this thread may do. Start the child in a new worktree, or ask the person to start it.";

/// The real folder of a child at `place` of a parent with `parent_mode` in `parent_folder`: a
/// link inside the folder of the parent can lead outside it (THR-070). A child in a folder whose
/// project files make its program run things with no question is refused to a parent that is
/// not in Full access, which may change those files with no question.
fn child_folder(
    (parent_mode, parent_folder): (Mode, &Path),
    place: &Place,
) -> Result<std::path::PathBuf, Stop> {
    match place {
        Place::Worktree => Ok(parent_folder.to_owned()),
        Place::Folder(folder) => {
            let folder = real(folder);
            if parent_mode != Mode::FullAccess && project_runs_things(&folder) {
                return Err(Stop::Refused(PROJECT_FILES.to_owned()));
            }
            Ok(folder)
        }
    }
}

/// `folder` as its real path, with each link followed; `folder` itself when it is not there,
/// so that the start refuses it later.
fn real(folder: &Path) -> std::path::PathBuf {
    std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_owned())
}

/// Whether the project files of `folder` make a program run something with no question: the
/// notice of the folder that a person reads before a start (THR-046).
fn project_runs_things(folder: &Path) -> bool {
    !crate::threads::notice::of_folder(folder).is_empty()
}

/// Why a start of a child does not go now.
enum Stop {
    /// It is refused: the words say why.
    Refused(String),
    /// It would pass a soft limit: it waits for the person (THR-114).
    AtLimit(Guidance),
}

/// Answers the start with the ID of the child when the runner started its program.
async fn answer_started(
    mut frames: mpsc::Receiver<String>,
    answer: oneshot::Sender<thread_mcp::Answer>,
) {
    let frame = frames.recv().await;
    let reply = frame.and_then(|frame| serde_json::from_str::<Reply>(&frame).ok());
    let result = match reply {
        Some(Reply::Done {
            result: Outcome::Started { thread, .. },
            ..
        }) => Ok(json!({ "thread": thread, "state": "starting" })),
        Some(Reply::Done {
            result: Outcome::Refused { why },
            ..
        }) => Err(format!(
            "The runner refused the start: {}.",
            refusal_word(&why)
        )),
        _ => Err("The start did not answer.".to_owned()),
    };
    let _ = answer.send(result);
}

#[test]
fn local_agent_delegation_preserves_the_route_without_a_vendor_argument() {
    let route = ProviderAddress::Local {
        origin: "https://example.invalid".into(),
        model: "@ollama/fixture:7b".into(),
    };
    for (program, other) in [
        (Program::ClaudeCode, Program::Codex),
        (Program::Codex, Program::ClaudeCode),
    ] {
        for model in [None, Some("@ollama/fixture:7b".into())] {
            let result = child_route(Some(&route), program, program, model);
            assert_eq!(result.ok(), Some((Some(route.clone()), None)));
        }
        assert!(child_route(Some(&route), program, other, None).is_err());
        assert!(child_route(Some(&route), program, program, Some("vendor".into())).is_err());
        assert!(child_route(Some(&ProviderAddress::Relay), program, program, None).is_err());
        assert_eq!(
            child_route(None, program, other, Some("vendor".into())).ok(),
            Some((None, Some("vendor".into())))
        );
    }
}
