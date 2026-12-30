//! K-E1 Sections 13.6 and 13.7 (PRJ-028): a merge answer reaches the client as its K7 code and
//! fixed words, never GitHub's text, and leaves an audit entry with its outcome.

use serde_json::json;
use sqlx::PgPool;

use super::{MERGE_MANY, clean, merge, merges, methods, sent};
use crate::{
    hub::error,
    projects::forge::{
        BASE,
        changes::{audits, events},
        forge, reply, sha,
    },
};

const GITHUB_TEXT: &str = "GITHUB-MERGE-TEXT-7731";

const UNKNOWN: &str =
    "GitHub did not answer. The change may have been made: look before you try again.";

/// A status, the words, the code and the recorded outcome.
type Case = (u16, &'static str, &'static str, &'static str);

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn od_e14_each_answer_to_a_merge_has_its_code_words_and_recorded_outcome(pool: PgPool) {
    let forge = forge(&pool).await;
    methods(&forge);
    let refused = "GitHub refused the merge.";
    let cases: [Case; 5] = [
        (405, refused, "CONFLICT", "refused"),
        (
            409,
            "The pull request changed since you looked. Read it again.",
            "CONFLICT",
            "refused",
        ),
        (422, refused, "CONFLICT", "refused"),
        (
            404,
            "GitHub has no such pull request, or the App may not change it.",
            "NOT_FOUND",
            "refused",
        ),
        (500, UNKNOWN, "UNAVAILABLE", "unknown"),
    ];
    for (n, (status, words, code, outcome)) in (1_u64..).zip(cases) {
        forge.ok(&format!("/pulls/{n}"), &clean(n));
        let said = json!({ "message": GITHUB_TEXT }).to_string();
        let path = format!("{BASE}/pulls/{n}/merge");
        (forge.kit.stub).reply_to("PUT", &path, reply(status, &[], &said));
        forge.clock.advance(2);

        let response = merge(&forge, n, &json!({})).await;

        assert_eq!(
            error(&response),
            (words.to_owned(), code.to_owned()),
            "{status}"
        );
        assert!(!response.to_string().contains(GITHUB_TEXT), "{response}");
        assert_eq!(sent(&forge, n).len(), 1, "{status}: sent once");
        let entries = audits(&pool).await;
        let entry = entries.last().unwrap();
        assert_eq!(entries.len(), usize::try_from(n).unwrap(), "one entry each");
        assert_eq!(entry["action"], "merge");
        assert_eq!(entry["change"]["outcome"], outcome, "{status}");
        assert_eq!(entry["change"]["target"], format!("pull_request#{n}"));
        assert!(!entry.to_string().contains(GITHUB_TEXT));
    }
    let severities: Vec<String> = events(&pool).await.into_iter().map(|e| e.0).collect();
    assert_eq!(severities, vec!["warning".to_owned(); 5]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn prj_028_a_bulk_merge_github_made_that_cannot_be_recorded_says_so_and_stops(pool: PgPool) {
    let forge = forge(&pool).await;
    methods(&forge);
    for number in [1, 2] {
        forge.ok(&format!("/pulls/{number}"), &clean(number));
        merges(&forge, number);
    }
    forge.kit.stub.hook(
        &format!("{BASE}/pulls/1/merge"),
        "ALTER TABLE events.audit_log ADD CONSTRAINT no_repository_entries \
         CHECK (target_type <> 'repository')",
    );
    let targets: Vec<_> = [1, 2]
        .map(|n| json!({ "repository": forge.repository, "number": n, "expectedHeadSha": sha(n) }))
        .into();

    let response = forge
        .kit
        .post(
            MERGE_MANY,
            json!({ "pullRequests": targets, "method": "MERGE" }),
        )
        .await;

    assert_eq!(
        error(&response),
        (
            "GitHub made the change, but the hub could not record it.".to_owned(),
            "INTERNAL".to_owned()
        ),
        "{response}"
    );
    assert_eq!(sent(&forge, 1).len(), 1, "sent once");
    assert!(sent(&forge, 2).is_empty(), "the hub stopped");
    assert!(audits(&pool).await.is_empty(), "nothing recorded");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn od_e14_a_pull_request_github_does_not_have_is_not_found_and_sends_nothing(pool: PgPool) {
    let forge = forge(&pool).await;
    methods(&forge);

    let response = merge(&forge, 4040, &json!({})).await;

    assert_eq!(
        error(&response),
        (
            "GitHub has no such pull request, or the App may not read it.".to_owned(),
            "NOT_FOUND".to_owned()
        )
    );
    assert!(sent(&forge, 4040).is_empty(), "nothing was sent");
    assert!(audits(&pool).await.is_empty(), "nothing was recorded");
}
