use std::path::{Path, PathBuf};

use agent_threads::control::MAX_PROJECTS;
use agent_threads::control::terminal::scripts::{
    Script, ScriptAction, ScriptProblem, ScriptRunStatus, remove, save,
};
use uuid::Uuid;

use crate::threads::runner::{
    project_runs::{Consume, ScriptLaunchScope},
    record::RecordSave,
};

use super::{
    FolderId, OpenTerminal, Runner, TerminalKey, TerminalOutcome, fits, no_worktree, refused,
    size_refused,
};

struct Scope {
    thread: Uuid,
    project: PathBuf,
    worktree: PathBuf,
    identity: FolderId,
}

#[derive(Clone, Copy)]
struct Launch {
    id: Uuid,
    revision: Uuid,
    session: Uuid,
    size: (u16, u16),
}

impl Scope {
    fn bind(&self, id: Uuid, revision: Uuid) -> ScriptLaunchScope {
        ScriptLaunchScope {
            thread: self.thread,
            worktree: self.worktree.clone(),
            identity: self.identity,
            id,
            revision,
        }
    }
}

impl Runner {
    pub(super) fn project_script_call(
        &mut self,
        thread: Uuid,
        worktree: &Path,
        action: ScriptAction,
    ) -> TerminalOutcome {
        let Some(scope) = self.script_scope(thread, worktree) else {
            return no_worktree();
        };
        match action {
            ScriptAction::List => self.project_script_list(scope),
            ScriptAction::Status { session } => {
                self.project_script_status(thread, worktree, session)
            }
            ScriptAction::Save { draft, previous } => self.project_script_edit(scope, |scripts| {
                save(scripts, draft, previous, Uuid::now_v7())
            }),
            ScriptAction::Remove { id, revision } => {
                self.project_script_edit(scope, |scripts| remove(scripts, id, revision))
            }
            ScriptAction::Prepare { id, revision } => {
                self.prepare_project_script(&scope, id, revision)
            }
            ScriptAction::Run {
                id,
                revision,
                session,
                rows,
                cols,
            } => self.run_project_script(
                &scope,
                Launch {
                    id,
                    revision,
                    session,
                    size: (rows, cols),
                },
            ),
        }
    }

    pub(super) fn project_script_status(
        &self,
        thread: Uuid,
        worktree: &Path,
        session: Uuid,
    ) -> TerminalOutcome {
        if self.registered_terminal_root(thread) != Some(worktree) {
            return no_worktree();
        }
        let Some(saved) = self.project_runs.status(thread, worktree, session) else {
            return refused("No project script receipt exists for this session.");
        };
        let key = TerminalKey {
            thread,
            session: Some(session),
        };
        let status = if saved == ScriptRunStatus::Submitted && !self.terminals.script_submitted(key)
        {
            ScriptRunStatus::Unconfirmed
        } else {
            saved
        };
        TerminalOutcome::ScriptStatus { session, status }
    }

    fn script_scope(&self, thread: Uuid, expected: &Path) -> Option<Scope> {
        let root = self.registered_terminal_root(thread)?;
        if root != expected {
            return None;
        }
        let worktree = self.git.terminal_worktree(thread, root)?;
        let identity = worktree.record().folder_id?;
        (FolderId::of(worktree.folder()) == Some(identity)).then(|| Scope {
            thread,
            project: worktree.record().project.clone(),
            worktree: worktree.folder().to_owned(),
            identity,
        })
    }

    fn project_script_list(&self, scope: Scope) -> TerminalOutcome {
        TerminalOutcome::ProjectScripts {
            scripts: self
                .project_scripts
                .get(&scope.project)
                .cloned()
                .unwrap_or_default(),
            project: scope.project,
            worktree: scope.worktree,
        }
    }

    fn project_script_edit(
        &mut self,
        scope: Scope,
        edit: impl FnOnce(&mut Vec<Script>) -> Result<bool, ScriptProblem>,
    ) -> TerminalOutcome {
        let mut scripts = self
            .project_scripts
            .get(&scope.project)
            .cloned()
            .unwrap_or_default();
        match edit(&mut scripts) {
            Ok(true) => {}
            Ok(false) => return self.project_script_list(scope),
            Err(problem) => return refused(&problem.to_string()),
        }
        if !self.project_scripts.contains_key(&scope.project)
            && self.project_scripts.len() >= MAX_PROJECTS
        {
            return refused("The local project script catalog is full.");
        }
        let previous = replace_scripts(self, &scope.project, scripts);
        match self.save_record() {
            RecordSave::Synced => self.project_script_list(scope),
            RecordSave::NotInstalled => {
                replace_scripts(self, &scope.project, previous.unwrap_or_default());
                refused("Anima could not save the project scripts.")
            }
            RecordSave::Unsynced => refused(
                "Anima wrote the project scripts but could not confirm they will survive a restart.",
            ),
        }
    }

    fn run_project_script(&mut self, scope: &Scope, launch: Launch) -> TerminalOutcome {
        if launch.session.is_nil() {
            return refused("This terminal session ID is invalid.");
        }
        if !fits(launch.size.0, launch.size.1) {
            return size_refused();
        }
        let Some(script) = self
            .exact_script(scope, launch.id, launch.revision)
            .cloned()
        else {
            return refused(&ScriptProblem::Changed.to_string());
        };
        let Some(registration) =
            self.git
                .terminal_registration(scope.thread, &scope.worktree, scope.identity)
        else {
            return no_worktree();
        };
        match self
            .project_runs
            .consume(launch.session, scope.bind(launch.id, launch.revision))
        {
            Consume::Submitted => {
                return refused("This launch was already submitted. Check its terminal session.");
            }
            Consume::Expired => {
                return refused("This launch approval expired. Review and run the script again.");
            }
            Consume::Fresh => {}
        }
        if !matches!(self.save_record(), RecordSave::Synced) {
            return refused("Anima could not record this launch. Review and run the script again.");
        }
        if self.registered_terminal_root(scope.thread) != Some(scope.worktree.as_path()) {
            return no_worktree();
        }
        self.terminals.open(
            OpenTerminal {
                key: TerminalKey {
                    thread: scope.thread,
                    session: Some(launch.session),
                },
                root: &scope.worktree,
                identity: scope.identity,
                registration: Some(registration),
                repository: None,
                script: Some(&script),
            },
            launch.size,
            &self.env,
        )
    }

    fn exact_script(&self, scope: &Scope, id: Uuid, revision: Uuid) -> Option<&Script> {
        self.project_scripts
            .get(&scope.project)?
            .iter()
            .find(|script| script.draft.id == id && script.revision == revision)
    }

    fn prepare_project_script(
        &mut self,
        scope: &Scope,
        id: Uuid,
        revision: Uuid,
    ) -> TerminalOutcome {
        if self.exact_script(scope, id, revision).is_none() {
            return refused(&ScriptProblem::Changed.to_string());
        }
        self.project_runs
            .prepare(scope.bind(id, revision))
            .map_or_else(
                || refused("Too many project script confirmations are open. Try again soon."),
                |session| TerminalOutcome::ScriptPrepared { session },
            )
    }
}

fn replace_scripts(
    runner: &mut Runner,
    project: &Path,
    scripts: Vec<Script>,
) -> Option<Vec<Script>> {
    if scripts.is_empty() {
        runner.project_scripts.remove(project)
    } else {
        runner.project_scripts.insert(project.to_owned(), scripts)
    }
}
