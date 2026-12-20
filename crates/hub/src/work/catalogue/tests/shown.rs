//! Who gets the generated values that the install shows one time (OD-HOST-127, task H288).

use crate::fleet::{access::TokenKind, events::ActorKind};

use super::super::shown::may_see;

#[test]
fn h288_only_a_person_who_signed_in_sees_a_value() {
    for token in [TokenKind::Login, TokenKind::Browser, TokenKind::CommandLine] {
        assert!(may_see(token, ActorKind::User), "{token:?}");
        assert!(!may_see(token, ActorKind::Agent), "{token:?} as an agent");
    }
    for token in [TokenKind::ApiKey, TokenKind::Builder] {
        for actor in [ActorKind::User, ActorKind::Agent, ActorKind::Hub] {
            assert!(!may_see(token, actor), "{token:?}");
        }
    }
}
