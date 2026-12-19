//! The call `set` (TH110): the person changes the model, the effort or the mode of a thread from
//! its next turn. Only the person makes it: a mode can give the agent more rights.

use agent_threads::control::{Action, Outcome, Refusal};
use agent_threads::drive::Model;

use super::super::Runner;
use super::super::accounts::Asked;
use super::super::log::Kind;
use super::super::thread::Changes;

impl Runner {
    pub(super) async fn set(&mut self, action: Action) -> Outcome {
        let refused = |why| Outcome::Refused { why };
        let Action::Set {
            thread: id,
            model,
            effort,
            mode,
            speed,
        } = action
        else {
            return refused(Refusal::BadValue);
        };
        // A model name becomes an argument of a later start: it keeps its alphabet (THR-040).
        let Ok(model) = model.as_deref().map(Model::new).transpose() else {
            return refused(Refusal::BadValue);
        };
        if model.is_none() && effort.is_none() && mode.is_none() && speed.is_none() {
            return refused(Refusal::BadValue);
        }
        let Some(thread) = self.threads.get_mut(&id) else {
            return refused(Refusal::UnknownThread);
        };
        let changes = Changes {
            model,
            effort,
            mode,
            speed,
        };
        let permitted = if thread.row.uses_local_model() {
            changes.model.is_none() && changes.effort.is_none() && changes.speed.is_none()
        } else {
            self.said
                .models
                .offers(thread.row.program, &changes.requested(&thread.row))
        };
        if !permitted {
            return refused(Refusal::BadValue);
        }
        match thread.set(changes) {
            Ok(steps) => {
                self.note(
                    Kind::Change,
                    Some(id),
                    "model, effort, speed or mode changed",
                );
                if self.apply(id, steps).await.is_err() {
                    return refused(Refusal::Holder);
                }
                self.save();
                Outcome::Ok
            }
            Err(why) => refused(why),
        }
    }
}

impl Runner {
    pub(super) async fn set_call(
        &mut self,
        action: Action,
        back: super::super::socket::Caller,
    ) -> Option<Outcome> {
        if let Action::Set {
            thread,
            model: Some(_),
            ..
        } = &action
            && self
                .threads
                .get(thread)
                .is_some_and(|t| t.row.uses_local_model())
        {
            self.select_local(action, back).await
        } else {
            Some(self.set(action).await)
        }
    }
    async fn select_local(
        &mut self,
        action: Action,
        back: super::super::socket::Caller,
    ) -> Option<Outcome> {
        use agent_threads::control::ProviderAddress;
        let Action::Set {
            thread: id,
            model: Some(name),
            effort: None,
            speed: None,
            mode: None,
        } = action
        else {
            return Some(Outcome::Refused {
                why: Refusal::BadValue,
            });
        };
        let row = &self.threads[&id].row;
        if !self.threads[&id].can_select_local()
            || matches!(&row.provider_address,Some(ProviderAddress::Local{origin,..}) if origin=="http://127.0.0.1:1" && anima_cli::model_address::agent::direct::builtin_target(&name).is_none())
            || name.trim().is_empty()
            || name.len() > 255
            || name.chars().any(char::is_control)
        {
            return Some(Outcome::Refused {
                why: Refusal::BadValue,
            });
        }
        let context = anima_cli::model_address::agent::direct::context_window(&name).await;
        let Some(thread) = self.threads.get_mut(&id) else {
            return Some(Outcome::Refused {
                why: Refusal::UnknownThread,
            });
        };
        if let Err(why) = thread.prepare_window(context) {
            return Some(Outcome::Refused { why });
        }
        self.request_local((id, name), context, back).await
    }

    async fn request_local(
        &mut self,
        (id, name): (uuid::Uuid, String),
        context: Option<u32>,
        back: super::super::socket::Caller,
    ) -> Option<Outcome> {
        let Some(command) = self
            .command(crate::threads::wire::Action::SelectLocal {
                thread: id.to_string(),
                model: name.clone(),
                context,
            })
            .await
        else {
            if let Some(thread) = self.threads.get_mut(&id) {
                thread.finish_window(false);
            }
            return Some(Outcome::Refused {
                why: Refusal::Holder,
            });
        };
        self.waits.insert(
            command,
            self.link.origin(),
            super::super::Waits::Local {
                thread: id,
                model: name,
                back,
            },
        );
        None
    }

    pub(in crate::threads::runner) fn selected_local(
        &mut self,
        id: uuid::Uuid,
        name: String,
        accepted: bool,
    ) -> Outcome {
        if let Some(thread) = self.threads.get_mut(&id) {
            thread.finish_window(accepted);
        }
        if !accepted {
            return Outcome::Refused {
                why: Refusal::Holder,
            };
        }
        if let Some(thread) = self.threads.get_mut(&id)
            && let Some(agent_threads::control::ProviderAddress::Local { model, .. }) =
                &mut thread.row.provider_address
        {
            model.clone_from(&name);
            thread.row.model = Some(name);
            let change = agent_threads::control::Change::State {
                state: thread.row.state,
                row: Box::new(thread.row.clone()),
            };
            self.publish(id, change);
            self.note(Kind::Change, Some(id), "local model changed");
            self.save();
            Outcome::Ok
        } else {
            Outcome::Refused {
                why: Refusal::UnknownThread,
            }
        }
    }
}

impl Changes {
    // A new model must support the settings the thread keeps. With the same
    // model, check only the settings that change.
    fn requested<'a>(&'a self, row: &'a agent_threads::control::ThreadRow) -> Asked<'a> {
        let keeps = self.model.is_some();
        Asked {
            model: self
                .model
                .as_ref()
                .map(Model::as_str)
                .or(row.model.as_deref()),
            effort: self.effort.or(row.effort.filter(|_| keeps)),
            speed: self
                .speed
                .as_deref()
                .or(row.speed.as_deref().filter(|_| keeps)),
        }
    }
}
