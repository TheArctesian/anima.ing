//! The 15-second work of voice control: whether each model may run now, its load, and what the voice program reads
//! (`contracts/compute/voice-models.md`, Sections 3 to 5).

use std::time::Duration;

use chrono::Utc;
use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::voice::Job;
use daemon_core::model_work::voice::published::{Reason, State};
use daemon_core::model_work::voice::standing::Standing;
use daemon_core::model_work::voice::switch::Agreed;
use tokio::sync::watch;
use tokio::time::{Instant, MissedTickBehavior, interval};

mod load;
mod pace;

use pace::Pace;

use super::policy::{Asked, Source};
use super::records::{self, Halt};
use super::{agreed, switch};
use crate::config::home::Home;
use crate::model::address::Jobs;
use crate::model::cycle::Node;
use crate::model::load::{now, voice::Named};
use crate::runtime::model_work::switch_on;

/// The time between two reads of the policy of the hub while voice models are on (Section 4).
const POLICY_EVERY: Duration = Duration::from_mins(5);

/// One model of voice control.
struct Track {
    state: State,
    /// The load that passed each check.
    serving: Option<Agreed>,
    pace: Pace,
}

impl Track {
    fn new() -> Self {
        Self {
            state: State::Off,
            serving: None,
            pace: Pace::default(),
        }
    }
}

struct Keeper {
    node: Node,
    source: Source,
    home: Home,
    speech: Track,
    choice: Track,
    /// The switch that the paces belong to.
    stamp: String,
    /// The last request of a person for a stopped model that the paces know.
    again: Option<String>,
    asked: Option<Instant>,
}

/// Looks at the switch, the limits and the copy each `every`, until `halted`. The servers end after it, with the daemon.
pub async fn keep(
    node: Node,
    source: Source,
    home: Home,
    (every, mut halted): (Duration, watch::Receiver<bool>),
) {
    let again = switch::asked_again(home.dir());
    let mut keeper = Keeper {
        node,
        source,
        home,
        speech: Track::new(),
        choice: Track::new(),
        stamp: String::new(),
        again,
        asked: None,
    };
    let mut ticks = interval(every);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            _ = halted.changed() => return,
            () = async {
                ticks.tick().await;
                keeper.tick().await;
            } => {}
        }
    }
}

impl Keeper {
    fn track(&self, job: Job) -> &Track {
        match job {
            Job::Speech => &self.speech,
            Job::Choice => &self.choice,
        }
    }

    fn track_mut(&mut self, job: Job) -> &mut Track {
        match job {
            Job::Speech => &mut self.speech,
            Job::Choice => &mut self.choice,
        }
    }

    fn policy(&self) -> Option<Standing> {
        let hub = (self.source.origin.as_str(), self.node.device);
        records::policy(&self.node.folders.state, hub)
    }

    /// The switch while it is on.
    fn set(&self) -> Option<switch::Set> {
        switch::read(self.home.dir())
            .unwrap_or_else(|error| {
                crate::report::voice_switch_unreadable(&error);
                None
            })
            .filter(|set| set.switch.on)
    }

    /// Ends the waits when a person asked for a stopped model since the last look.
    fn heed_a_person(&mut self) {
        let again = switch::asked_again(self.home.dir());
        if self.again != again {
            self.again = again;
            self.speech.pace.asked();
            self.choice.pace.asked();
        }
    }

    async fn tick(&mut self) {
        let set = self.set();
        let on = set.is_some();
        let (mut speech, mut choice) = (None, None);
        if let Some(set) = set {
            if self.stamp != set.stamp {
                // A person turned voice models on again, so nothing of before holds a load back.
                self.stamp = set.stamp;
                self.speech.pace = Pace::default();
                self.choice.pace = Pace::default();
            }
            self.heed_a_person();
            (speech, choice) = (set.switch.speech, set.switch.choice);
        }
        // The first load uses the kept policy and does not wait for the hub.
        if on && self.policy().is_none() {
            self.ask().await;
        }
        let jobs = [(Job::Speech, speech), (Job::Choice, choice)]
            .map(|(job, agreed)| (job, self.permitted(job, agreed)));
        // The voice program reads each end before a server stops.
        for (job, permitted) in &jobs {
            if let Err(state) = permitted {
                let track = self.track_mut(*job);
                (track.state, track.serving) = (*state, None);
            }
        }
        self.publish().await;
        for (job, permitted) in jobs {
            match permitted {
                Ok((agreed, share)) => {
                    self.name(job, &agreed).await;
                    self.run(job, &agreed, share).await;
                }
                Err(state) => self.end(job, state).await,
            }
        }
        if on && self.asked.is_none_or(|at| at.elapsed() >= POLICY_EVERY) {
            self.ask().await;
        }
    }

    /// Unloads the copy; a stopped copy keeps its name, so that an order of the hub for it is heard.
    async fn end(&self, job: Job, state: State) {
        self.unload(job).await;
        if state == State::Off {
            self.node.loads.name_voice(job, None).await;
        }
    }

    /// Names the copy of the person; a different one of before goes first.
    async fn name(&mut self, job: Job, agreed: &Agreed) {
        let before = self.node.loads.named_voice(job).await;
        if before.is_some_and(|named| named.copy != agreed.copy) {
            self.track_mut(job).serving = None;
            self.change(job, State::Loading).await;
            self.unload(job).await;
        }
        let named = Named {
            copy: agreed.copy,
            stamp: self.stamp.clone(),
        };
        self.node.loads.name_voice(job, Some(named)).await;
    }

    /// Asks the hub for the policy. Only silence keeps the last answer: a refusal, a different hub or the end of the
    /// enrolment deletes it.
    async fn ask(&mut self) {
        self.asked = Some(Instant::now());
        let state = &self.node.folders.state;
        match (self.source.ask)().await {
            Asked::Limits(policy) => {
                records::keep_policy(state, (&self.source.origin, self.node.device), policy);
            }
            Asked::Ended => records::forget_policy(state),
            Asked::Silent => {}
        }
    }

    async fn publish(&self) {
        let jobs = Jobs {
            speech: self.speech.state,
            choice: self.choice.state,
        };
        let serving = self
            .choice
            .serving
            .as_ref()
            .filter(|_| self.choice.state == State::Ready)
            .map(|agreed| (self.node.device, agreed.copy));
        self.node
            .loads
            .publish_voice(&self.node.servers, jobs, serving)
            .await;
    }

    async fn change(&mut self, job: Job, state: State) {
        self.track_mut(job).state = state;
        self.publish().await;
    }

    /// The copy with its memory share now, or the state of a model that may not run.
    fn permitted(&self, job: Job, agreed: Option<Agreed>) -> Result<(Agreed, u8), State> {
        let agreed = agreed.ok_or(State::Off)?;
        match self.share(job, &agreed) {
            Ok(share) => Ok((agreed, share)),
            Err(reason) => Err(State::Stopped(reason)),
        }
    }

    fn share(&self, job: Job, agreed: &Agreed) -> Result<u8, Reason> {
        if !switch_on(&self.home) {
            return Err(Reason::SwitchOff);
        }
        let policy = self.policy().ok_or(Reason::PolicyUnknown)?;
        let share = policy.share(Utc::now())?;
        let state = &self.node.folders.state;
        let release = self.release(job);
        if let Some(halt) = records::halt(state, job) {
            let same_runtime = halt.release.is_none() || halt.release == release;
            if halt.stamp == self.stamp && same_runtime {
                return Err(halt.reason);
            }
            records::end_halt(state, job);
        }
        if self.node.settings.sandbox {
            return Err(Reason::Isolation);
        }
        if agreed::seen(&self.node.folders.models, agreed.copy).is_err() {
            return Err(Reason::CopyMissing);
        }
        if release.is_none() {
            return Err(Reason::RuntimeMissing);
        }
        Ok(share)
    }

    async fn run(&mut self, job: Job, agreed: &Agreed, share: u8) {
        if self.track(job).serving.as_ref() == Some(agreed) {
            if self.serves(job, agreed).await {
                return self.change(job, State::Ready).await;
            }
            let track = self.track_mut(job);
            track.serving = None;
            track.pace.lost(agreed.copy, now());
        }
        let pace = &self.track(job).pace;
        if now() < pace.not_before {
            let reason = pace.waiting.unwrap_or(Reason::LoadFailed);
            return self.change(job, State::Stopped(reason)).await;
        }
        self.change(job, State::Loading).await;
        let state = match self.bring_up(job, agreed, share).await {
            Ok(()) => {
                let track = self.track_mut(job);
                track.serving = Some(agreed.clone());
                track.pace.loaded(now());
                State::Ready
            }
            Err(cause) => State::Stopped(self.failed(job, cause)),
        };
        self.change(job, state).await;
    }

    fn failed(&mut self, job: Job, cause: Cause) -> Reason {
        crate::report::voice_model_failed(cause);
        let reason = Reason::from(cause);
        if reason.waits_for_a_person() || cause == Cause::LoadCrash {
            let halt = Halt {
                stamp: self.stamp.clone(),
                reason,
                release: self.release(job),
            };
            records::keep_halt(&self.node.folders.state, job, &halt);
        } else {
            self.track_mut(job).pace.failed(cause, now());
        }
        reason
    }
}
