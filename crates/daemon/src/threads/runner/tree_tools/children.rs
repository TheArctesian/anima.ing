//! The start of a child and the stop of a thread below (THR-068 to THR-072): a child has the
//! reach of its parent and never more, starts only on this machine, and is recorded with the
//! thread that started it. A start or a stop that the runner refuses is shown on the thread that
//! asked for it.

use agent_threads::control::{Change, Limits, OVER_LIMIT, Outcome, Reply};
use std::path::Path;

use agent_threads::drive::{DriveEvent, Mode, Program};
use agent_threads::tree::{Place, TreeCall, within};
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
        let new = match self.child_of(actor, start) {
            Ok(new) => new,
            Err(words) => {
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
    /// limits of its tree (THR-114) and the hold of its tree (THR-110).
    fn child_of(&mut self, actor: Uuid, start: TreeCall) -> Result<NewThread, String> {
        let TreeCall::Start {
            brief,
            program,
            model,
            mode,
            place,
            machine,
        } = start
        else {
            return Err(OUTSIDE.to_owned());
        };
        let parent = &self.threads.get(&actor).ok_or(OUTSIDE)?.row;
        let mode = mode.unwrap_or(parent.mode);
        let folder = match &place {
            Place::Worktree => parent.folder.clone(),
            Place::Folder(folder) => folder.clone(),
        };
        self.may_start_child(actor, (program, mode, &folder), machine.as_deref())?;
        Ok(NewThread {
            managed_id: None,
            side_chat: None,
            side_chat_capable: false,
            tree: TreeStart {
                parent: Some(actor),
                mcp_config: None,
            },
            program,
            provider_address: None,
            folder,
            mode,
            model,
            effort: None,
            speed: None,
            prompt: agent_threads::tree::clean(&brief),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: matches!(place, Place::Worktree).then_some(NewWorktree { base: None }),
            profile: None,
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
    ) -> Result<(), String> {
        let forest = self.forest();
        let root = forest.root(actor);
        if let Some(held) = self.tree_hold(root) {
            return Err(format!("This tree waits for the person: {held}."));
        }
        let parent = &self.threads.get(&actor).ok_or(OUTSIDE)?.row;
        within((parent.mode, &parent.folder), (mode, folder), machine)
            .map_err(|wider| format!("Refused: {wider}."))?;
        if program == Program::Codex && mode == Mode::Plan {
            return Err(
                "Refused: Codex has no plan mode; choose a different mode or Claude Code."
                    .to_owned(),
            );
        }
        over_limits(
            self.limits,
            forest.depth(actor) + 1,
            forest.children(actor).len(),
        )?;
        self.tree
            .rates
            .turn(root, chrono::Utc::now())
            .map_err(|over| {
                let words = over.to_string();
                self.hold_tree(root, &words);
                format!("This tree waits for the person: {words}.")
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

/// A start past the soft limit of the depth of a tree or of the children of one thread is
/// refused; only the person raises a limit (THR-114).
fn over_limits(limits: Limits, depth: usize, children: usize) -> Result<(), String> {
    let depth_over = u32::try_from(depth).map_or(true, |depth| depth > limits.depth);
    let children_over = u32::try_from(children).map_or(true, |count| count >= limits.children);
    if depth_over || children_over {
        return Err(format!(
            "{OVER_LIMIT} The person raises the limit; an agent cannot (depth {}, children of one thread {}).",
            limits.depth, limits.children
        ));
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::over_limits;
    use agent_threads::control::Limits;

    #[test]
    fn thr_114_a_child_past_the_depth_or_the_children_of_one_thread_is_refused() {
        let limits = Limits::FIRST;
        assert!(over_limits(limits, 3, 4).is_ok());
        assert!(over_limits(limits, 4, 0).is_err(), "depth 3 is the most");
        assert!(
            over_limits(limits, 1, 5).is_err(),
            "5 children are the most"
        );
    }
}
