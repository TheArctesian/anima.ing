//! Replay receipts that lack provider evidence for one or more usage categories.

use super::{Fixture, Source, Splits, Value, contribution, fresh_session, tally};

#[test]
fn th85_optional_cache_writes_and_a_copied_fork_receipt_remain_unknown() {
    let fixture = Fixture {
        id: "measured-parent",
        worktree: "/fixture/worktrees/parent",
        parent: None,
        last: Some([12, 0, 0, 5]),
    };
    // Codex 0.174 app-server does not require cacheWriteInputTokens in the breakdown.
    let rollout = fixture
        .rollout()
        .lines()
        .map(|line| {
            let mut event: Value = serde_json::from_str(line).expect("rollout frame");
            if event["payload"]["type"] == "token_count" {
                for key in ["last_token_usage", "total_token_usage"] {
                    event["payload"]["info"][key]
                        .as_object_mut()
                        .expect("synthetic receipt")
                        .remove("cache_write_input_tokens");
                }
            }
            event.to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");
    let measured = fresh_session(&tally(Source::Codex, &rollout), &rollout, fixture.id);
    assert_eq!(
        measured,
        Splits {
            uncached: None,
            cache_read: Some(0),
            cache_write: None,
            output: Some(5),
        },
        "a reported zero is distinct from an absent optional field, including on replay"
    );
    assert_eq!(measured.fixture_cost(), None);

    let copied_prefix = Fixture {
        id: "durable-fork",
        parent: Some(fixture.id),
        ..fixture
    };
    let (fork, _) = contribution(&copied_prefix);
    assert_eq!(fork.splits, Splits::UNKNOWN);
    assert_eq!(fork.fictional_cost_units, None);
}
