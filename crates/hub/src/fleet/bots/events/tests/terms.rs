//! The terms gate of an event (THR-273, THR-274; BOT-033, OD-THR132 B, R-765): a subscription login
//! may serve each trigger, but a Codex run on a subscription login must never start from an event
//! that a stranger can make. The hub reads no kind of login, so the gate refuses each event of a stranger
//! for each program, in each state of the bot. The audit entry of the refusal names the account by
//! its digits only (THR-280).

use proptest::prelude::*;
use uuid::Uuid;

use super::{ASKER, all_kinds, at};
use crate::fleet::bots::{
    events::{
        Event,
        gate::{PENDING_MOST, Verdict, verdict},
    },
    model::{Bot, Place, Program, Reason, Terms, TriggerKind},
    trail,
};

fn program() -> impl Strategy<Value = Program> {
    prop_oneof![Just(Program::Codex), Just(Program::ClaudeCode)]
}

fn kind() -> impl Strategy<Value = TriggerKind> {
    prop_oneof![
        Just(TriggerKind::Mention),
        Just(TriggerKind::Label),
        Just(TriggerKind::FailedWorkflowRun),
    ]
}

/// An account that is not on "Who may ask", or none at all.
fn stranger() -> impl Strategy<Value = Option<i64>> {
    prop_oneof![
        Just(None),
        (1_i64..=1 << 53)
            .prop_filter("not on the list", |id| *id != ASKER)
            .prop_map(Some),
    ]
}

/// A bot in any state that a stranger may meet: each program, place, pause, terms and sign-in.
fn bot_in() -> impl Strategy<Value = Bot> {
    (program(), any::<(bool, bool, bool, bool)>()).prop_map(
        |(program, (on_hub, paused, confirmed, hub_sign_in))| {
            let mut bot = all_kinds();
            let place = if on_hub {
                Place::Hub
            } else {
                Place::Node {
                    device: Uuid::now_v7().into(),
                    folder: "/srv/repo".to_owned(),
                }
            };
            bot.definition.program = program;
            bot.definition.place = place.clone();
            bot.paused = paused;
            bot.hub_sign_in = hub_sign_in;
            bot.terms = confirmed.then(|| Terms {
                at: at(0),
                revision: 1,
                program,
                place,
            });
            bot
        },
    )
}

fn event_of(kind: TriggerKind, asker: Option<i64>, login: &str, from_fork: bool) -> Event {
    Event {
        key: "opened:7".to_owned(),
        kind,
        reference: "issue#7".to_owned(),
        asker,
        asker_login: Some(login.to_owned()),
        from_fork,
        at: at(1),
    }
}

proptest! {
    /// BOT-033: no event of an account off the list makes a run wait, whatever the program, the
    /// login, the state of the bot or the login that the event shows.
    #[test]
    fn th199_bot_033_an_event_of_a_stranger_never_waits_for_a_run(
        bot in bot_in(),
        pending in 0..=PENDING_MOST + 5,
        kind in kind(),
        asker in stranger(),
        from_fork in any::<bool>(),
        login in "[a-z]{8,16}",
    ) {
        let event = event_of(kind, asker, &login, from_fork);
        let decided = verdict(&bot, &event, pending);
        let expected = if from_fork { Reason::Fork } else { Reason::NotOnList };
        prop_assert_eq!(decided, Verdict::Refused(expected));
        let entry = trail::triggered(&bot, &event, bot.definition.repository, decided);
        prop_assert!(!entry.message.contains(&login));
        prop_assert!(!entry.change.to_string().contains(&login), "{}", entry.change);
    }

    /// OD-THR129, BOT-033: a failed run whose head is a fork starts nothing, also when an account
    /// on the list started it, because the code of the run came from a stranger.
    #[test]
    fn th199_bot_033_a_fork_of_an_account_on_the_list_never_waits(
        bot in bot_in(),
        pending in 0..=PENDING_MOST + 5,
    ) {
        let event = event_of(TriggerKind::FailedWorkflowRun, Some(ASKER), "octo", true);
        prop_assert_eq!(
            verdict(&bot, &event, pending),
            Verdict::Refused(Reason::Fork)
        );
    }
}

/// OD-THR132 B: an account on the list may start a Codex run of a confirmed bot on the hub; the
/// subscription login is an accepted risk, so the gate has no other refusal for it.
#[test]
fn th199_od_thr132_an_account_on_the_list_waits_for_a_run_of_codex() {
    let mut bot = all_kinds();
    bot.hub_sign_in = true;
    bot.terms = Some(Terms {
        at: at(0),
        revision: 1,
        program: Program::Codex,
        place: Place::Hub,
    });
    let event = event_of(TriggerKind::Mention, Some(ASKER), "octo", false);
    assert_eq!(
        verdict(&bot, &event, 0),
        Verdict::Waits(Reason::RunnerNotReady)
    );
}
