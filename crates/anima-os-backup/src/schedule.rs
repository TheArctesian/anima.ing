//! When a copy is due. The caller asks often; the answer depends only on the arguments.
use chrono::{DateTime, Days, LocalResult, NaiveDate, NaiveTime, TimeDelta, TimeZone as _, Utc};
use chrono_tz::Tz;

use crate::{failure::Reason, state::History};

/// How long after its time a job that stops something may still start.
const NIGHT: TimeDelta = TimeDelta::hours(3);
const TOO_OLD: TimeDelta = TimeDelta::hours(48);
const WAIT_FOR_PLACE: TimeDelta = TimeDelta::hours(6);
/// Each try can stop the application and add a copy.
const TRIES: u32 = 4;
const FIRST_PAUSE: TimeDelta = TimeDelta::minutes(15);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schedule {
    pub time_zone: Tz,
    pub at: NaiveTime,
    /// The copy stops an application for longer than a snapshot.
    pub stops: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    pub now: DateTime<Utc>,
    /// The clock was set from the network since the start.
    pub set: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    Now,
    Wait(Wait),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// The newest copy is current. The time is the next turn.
    Until(DateTime<Utc>),
    /// The last try failed. The time is the next try of this turn.
    Again(DateTime<Utc>),
    /// This turn is missed: the place stayed away, or the tries are used up. The time is the next turn.
    Missed(DateTime<Utc>),
    /// A start by day would stop the application. The time is the next turn.
    Night(DateTime<Utc>),
    /// The clock is behind the last record and was not set: a copy now would get a false date.
    Clock,
}

impl Schedule {
    /// One missed turn or many make one copy.
    #[must_use]
    pub fn due(&self, clock: Clock, history: &History) -> Due {
        let now = clock.now;
        let future = |at: DateTime<Utc>| at > now;
        if !clock.set && history.latest().is_some_and(future) {
            return Due::Wait(Wait::Clock);
        }
        // With a set clock, a record from the future came from a clock that was wrong then.
        let copied = history.copied.filter(|at| !future(*at));
        let away = history.away_since.filter(|at| !future(*at));

        let (turn, next) = self.turns(now);
        if copied.is_some_and(|at| at >= turn) {
            return Due::Wait(Wait::Until(next));
        }
        if away.is_some_and(|since| since >= turn && now - since > WAIT_FOR_PLACE) {
            return Due::Wait(Wait::Missed(next));
        }
        if let Some(tried) = history.tried.filter(|at| (turn..=now).contains(at))
            && history.tries > 0
        {
            let ended = history.failure.is_some_and(Reason::ends_the_turn);
            if ended || history.tries >= TRIES {
                return Due::Wait(Wait::Missed(next));
            }
            let again = tried + FIRST_PAUSE * (1 << (history.tries - 1));
            if again > now {
                return Due::Wait(Wait::Again(again));
            }
        }
        let fresh = copied.is_some_and(|at| now - at <= TOO_OLD);
        if self.stops && fresh && now - turn > NIGHT {
            return Due::Wait(Wait::Night(next));
        }
        Due::Now
    }

    /// The start of the turn that `now` belongs to.
    #[must_use]
    pub fn turn(&self, now: DateTime<Utc>) -> DateTime<Utc> {
        self.turns(now).0
    }

    /// The last turn at or before `now`, and the first one after it.
    fn turns(&self, now: DateTime<Utc>) -> (DateTime<Utc>, DateTime<Utc>) {
        let today = now.with_timezone(&self.time_zone).date_naive();
        let turn = self.on(today);
        if turn > now {
            (self.on(today - Days::new(1)), turn)
        } else {
            (turn, self.on(today + Days::new(1)))
        }
    }

    /// The turn of a day. A time that the clocks skip moves to the first minute that exists; of a
    /// time that comes twice, the first one counts.
    fn on(&self, day: NaiveDate) -> DateTime<Utc> {
        const MINUTES_OF_TWO_DAYS: i64 = 2 * 24 * 60;
        let wanted = day.and_time(self.at);
        (0..MINUTES_OF_TWO_DAYS)
            .find_map(|minutes| {
                let local = wanted + TimeDelta::minutes(minutes);
                match self.time_zone.from_local_datetime(&local) {
                    LocalResult::Single(at) | LocalResult::Ambiguous(at, _) => Some(at.to_utc()),
                    LocalResult::None => None,
                }
            })
            .unwrap_or_else(|| wanted.and_utc())
    }
}

#[cfg(test)]
mod tests;
