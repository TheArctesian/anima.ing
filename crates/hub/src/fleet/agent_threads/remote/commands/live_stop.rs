//! A stop by the thread alone (R-773, OD-THR152 A): a key of scope WRITE stops a thread
//! without a process ID. The hub takes the one target of that kind from the live offer of the
//! thread; with no live offer, or no such target, the stop is `target_stale`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Error, Owner, Payload, StopTarget, control};

/// What a stop by the thread ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::fleet) enum LiveStop {
    /// The turn that runs now.
    Interrupt,
    /// The process of the thread.
    End,
}

/// The `Stop` command for a `StopLive` request; `None` for each other payload.
pub(super) async fn resolve(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    launch: Uuid,
    payload: &Payload,
) -> Result<Option<Payload>, Error> {
    let Payload::StopLive { stop } = payload else {
        return Ok(None);
    };
    let offer = control::live(conn, owner, launch, at)
        .await?
        .ok_or(Error::Refused("target_stale"))?;
    let target = pick(&offer.stop_targets, *stop).ok_or(Error::Refused("target_stale"))?;
    Ok(Some(Payload::Stop { target }))
}

/// The one offered target of the kind `stop`; none when there is no such target or more than one.
pub(in super::super) fn pick(targets: &[StopTarget], stop: LiveStop) -> Option<StopTarget> {
    let mut matching = targets.iter().filter(|target| {
        matches!(
            (target, stop),
            (StopTarget::Interrupt { .. }, LiveStop::Interrupt)
                | (StopTarget::End { .. }, LiveStop::End)
        )
    });
    let first = matching.next()?;
    matching.next().is_none().then(|| first.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interrupt(turn: &str) -> StopTarget {
        StopTarget::Interrupt {
            process: "p-1".to_owned(),
            turn: turn.to_owned(),
        }
    }

    #[test]
    fn r_codev6k_a_stop_by_the_thread_takes_the_one_offered_target_of_its_kind() {
        let end = StopTarget::End {
            process: "p-1".to_owned(),
        };
        let targets = [interrupt("t-1"), end.clone()];
        assert!(pick(&targets, LiveStop::Interrupt) == Some(interrupt("t-1")));
        assert!(pick(&targets, LiveStop::End) == Some(end));
        assert!(pick(&[end_only()], LiveStop::Interrupt).is_none());
        assert!(pick(&[interrupt("t-1"), interrupt("t-2")], LiveStop::Interrupt).is_none());
        assert!(pick(&[], LiveStop::End).is_none());
    }

    fn end_only() -> StopTarget {
        StopTarget::End {
            process: "p-1".to_owned(),
        }
    }
}
