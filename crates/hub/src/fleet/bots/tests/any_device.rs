//! The place "any device" of a bot (THR-291, task TH221): its check, the warning of a small hub
//! and the sign-in that it needs.

use uuid::Uuid;

use super::{bot, draft, refused_fields};
use crate::fleet::bots::{
    definition::{self, Draft},
    model::{Place, Reason, State},
};

#[test]
fn any_device_names_no_node_and_is_refused_with_a_place() {
    let any = Draft {
        any_device: true,
        ..draft()
    };
    let checked = definition::check(any.clone()).expect("any device alone is valid");
    assert_eq!(checked.place, Place::AnyDevice);
    let both = Draft {
        place: Some((Uuid::now_v7().to_string(), "/home/a/repo".to_owned())),
        ..any
    };
    assert_eq!(refused_fields(both), vec!["anyDevice"]);
}

#[test]
fn a_small_hub_warns_a_bot_that_may_run_on_the_hub() {
    let mut bot = bot();
    assert!(super::super::hub_load_warning(&bot, true));
    bot.definition.place = Place::AnyDevice;
    assert!(
        super::super::hub_load_warning(&bot, true),
        "any device may pick the hub"
    );
    assert!(!super::super::hub_load_warning(&bot, false));
    bot.definition.place = Place::Node {
        device: Uuid::now_v7().into(),
        folder: "/home/a/repo".to_owned(),
    };
    assert!(!super::super::hub_load_warning(&bot, true));
}

#[test]
fn a_bot_on_any_device_needs_no_copy_of_the_sign_in_on_the_hub() {
    let mut bot = bot();
    bot.hub_sign_in = false;
    bot.definition.place = Place::AnyDevice;
    assert_eq!(
        bot.state(),
        (State::Waiting, Some(Reason::TermsNotConfirmed))
    );
}
