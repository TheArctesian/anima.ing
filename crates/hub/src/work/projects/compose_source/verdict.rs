//! What the hub does with a newer commit of a followed branch: pure, so each rule of the ruling
//! is a test (R-NEW-h23source).

use std::collections::BTreeSet;

use provider_github::live::commits::Ancestry;

use super::model::{Follow, Held};

/// The outcome of one check of a followed branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// The branch is at the applied commit.
    Unchanged,
    /// The newer commit waits, under each follow mode, for the reason given.
    Hold(Held),
    /// The newer commit waits for the operator (REVIEW).
    Wait,
    /// The newer commit is applied by itself (AUTO).
    Apply,
}

/// The facts of a newer commit that the verdict reads.
pub(super) struct Newer<'a> {
    pub ancestry: Ancestry,
    /// The variables the applied file refers to.
    pub applied: &'a [String],
    /// The variables the newer file refers to.
    pub referenced: &'a BTreeSet<String>,
    /// The newer file passes the Compose rules with the operator's environment file.
    pub rules_pass: bool,
}

/// A force-push, a new variable or a rule refusal holds the change even under AUTO; AUTO
/// applies only a commit that clears each of them.
pub(super) fn verdict(follow: Follow, newer: &Newer<'_>) -> Verdict {
    if newer.ancestry == Ancestry::Identical {
        return Verdict::Unchanged;
    }
    if newer.ancestry == Ancestry::Rewritten {
        return Verdict::Hold(Held::HistoryRewritten);
    }
    if newer
        .referenced
        .iter()
        .any(|name| !newer.applied.iter().any(|known| known == name))
    {
        return Verdict::Hold(Held::NewVariable);
    }
    if !newer.rules_pass {
        return Verdict::Hold(Held::RulesRefused);
    }
    match follow {
        Follow::Auto => Verdict::Apply,
        Follow::Review | Follow::Pinned => Verdict::Wait,
    }
}
