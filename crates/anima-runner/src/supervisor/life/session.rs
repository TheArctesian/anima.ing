//! The life of the program of a session after its start (K12 Sections 7.3 and 7.4; TH210,
//! R-NEW-hubsessions): the run reads the lines of the program and the commands of a person at
//! once, sends its offer each time it changes and each 10 seconds (the hub keeps an offer for 30
//! seconds, K10 Section 6.5), and answers each command with `commandResult`. A stop of the end of
//! the process ends the run with the cause `operator`.

use std::time::Duration;

use anima_runner_channel::message::from_runner::{CommandResult, FromRunner, Offer};
use tokio::{
    sync::mpsc,
    time::{Instant, MissedTickBehavior, interval_at},
};

use super::{Ending, code, talk::Talk};
use crate::supervisor::runs::Commanded;

/// How often the run sends its offer again (K12 Section 7.3).
pub const OFFER_EVERY: Duration = Duration::from_secs(10);

impl Talk<'_> {
    async fn offer(&self, offer: Option<serde_json::Value>) {
        if let Some(offer) = offer {
            let offer = Offer {
                run: self.run,
                offer,
            };
            drop(self.outbound.send(FromRunner::Offer(offer)).await);
        }
    }

    async fn offer_if_changed(&mut self) {
        let changed = self
            .control
            .as_mut()
            .and_then(super::control::Control::changed);
        self.offer(changed).await;
    }

    /// Applies one command of a person and answers it; `Some` ends the run.
    async fn apply(&mut self, commanded: Commanded) -> Option<Ending> {
        let applied = self.control.as_mut()?.command(commanded.payload);
        let mut result = applied.result;
        let mut ending = None;
        if result.is_ok()
            && let Err(failed) = self.write(applied.lines).await
        {
            result = Err(None);
            ending = Some(failed);
        }
        let answer = CommandResult {
            id: commanded.id,
            outcome: code(if result.is_ok() {
                "recorded"
            } else {
                "refused"
            }),
            cause: result.err().flatten().map(code),
        };
        drop(self.outbound.send(FromRunner::CommandResult(answer)).await);
        if applied.end && ending.is_none() {
            ending = Some(Ending {
                outcome: code("stopped"),
                cause: Some(code("operator")),
            });
        }
        ending
    }

    /// The session from its first lines to its end (see the module).
    pub(super) async fn converse(
        &mut self,
        opening: Vec<String>,
        commands: &mut mpsc::Receiver<Commanded>,
    ) -> Ending {
        if let Err(ending) = self.write(opening).await {
            return ending;
        }
        self.offer_if_changed().await;
        let mut every = interval_at(Instant::now() + OFFER_EVERY, OFFER_EVERY);
        every.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            let ending = tokio::select! {
                line = self.next() => match line {
                    Ok(line) => self.heard(&line).await,
                    Err(ending) => Some(ending),
                },
                Some(commanded) = commands.recv() => self.apply(commanded).await,
                _ = every.tick() => {
                    let current = self.control.as_ref().and_then(super::control::Control::current);
                    self.offer(current).await;
                    None
                }
            };
            if let Some(ending) = ending {
                return ending;
            }
            self.offer_if_changed().await;
        }
    }
}
