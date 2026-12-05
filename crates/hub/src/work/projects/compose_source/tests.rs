//! The rules of the ruling on a followed branch (R-NEW-h23source), as the pure verdict reads them.

use std::collections::BTreeSet;

use provider_github::live::commits::Ancestry;

use super::{
    model::{Follow, Held},
    verdict::{Newer, Verdict, verdict},
};

fn newer<'a>(
    ancestry: Ancestry,
    referenced: &'a BTreeSet<String>,
    applied: &'a [String],
    rules_pass: bool,
) -> Newer<'a> {
    Newer {
        ancestry,
        applied,
        referenced,
        rules_pass,
    }
}

#[test]
fn host_039_auto_applies_only_a_forward_commit_that_passes_each_check() {
    let applied = vec!["TAG".to_owned()];
    let same: BTreeSet<String> = ["TAG"].map(str::to_owned).into();
    let clean = newer(Ancestry::Ahead, &same, &applied, true);
    assert_eq!(verdict(Follow::Auto, &clean), Verdict::Apply);
    assert_eq!(verdict(Follow::Review, &clean), Verdict::Wait);
}

#[test]
fn host_039_a_force_push_a_new_variable_or_a_rule_refusal_holds_even_under_auto() {
    let applied = vec!["TAG".to_owned()];
    let same: BTreeSet<String> = ["TAG"].map(str::to_owned).into();
    let more: BTreeSet<String> = ["TAG", "DB_PASSWORD"].map(str::to_owned).into();
    for follow in [Follow::Auto, Follow::Review] {
        let rewritten = newer(Ancestry::Rewritten, &same, &applied, true);
        assert_eq!(
            verdict(follow, &rewritten),
            Verdict::Hold(Held::HistoryRewritten)
        );
        let variable = newer(Ancestry::Ahead, &more, &applied, true);
        assert_eq!(verdict(follow, &variable), Verdict::Hold(Held::NewVariable));
        let refused = newer(Ancestry::Ahead, &same, &applied, false);
        assert_eq!(verdict(follow, &refused), Verdict::Hold(Held::RulesRefused));
    }
}

#[test]
fn host_039_a_branch_at_the_applied_commit_changes_nothing_and_fewer_variables_pass() {
    let applied = vec!["TAG".to_owned(), "OLD".to_owned()];
    let fewer: BTreeSet<String> = ["TAG"].map(str::to_owned).into();
    let identical = newer(Ancestry::Identical, &fewer, &applied, true);
    assert_eq!(verdict(Follow::Auto, &identical), Verdict::Unchanged);
    let ahead = newer(Ancestry::Ahead, &fewer, &applied, true);
    assert_eq!(verdict(Follow::Auto, &ahead), Verdict::Apply);
}

#[test]
fn host_039_the_stored_codes_read_back_and_unknown_text_is_no_hold() {
    for held in [
        Held::RulesRefused,
        Held::NewVariable,
        Held::HistoryRewritten,
    ] {
        assert_eq!(Held::from_stored(held.as_str()), Some(held));
    }
    assert_eq!(Held::from_stored("other"), None);
    for follow in [Follow::Pinned, Follow::Review, Follow::Auto] {
        assert_eq!(Follow::from_stored(follow.as_str()), follow);
    }
}

#[test]
fn host_039_an_environment_file_of_the_repository_is_never_read() {
    use super::reading::is_environment_file;
    assert!(is_environment_file(".env"));
    assert!(is_environment_file("deploy/.env.production"));
    assert!(is_environment_file("deploy/.ENV"));
    assert!(!is_environment_file("deploy/compose.yaml"));
    assert!(!is_environment_file("env/compose.yaml"));
}
