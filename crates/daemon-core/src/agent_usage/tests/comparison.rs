//! Controlled TH85 comparisons through the K8 Codex rollout reader.

use serde::Serialize;
use serde_json::{Value, json};

use super::{Source, Tally, days_of, tally};
use crate::agent_usage::Tokens;

mod evidence;

const TASK: &str = "How many jobs are active in this fixture? active, completed, active";
const ANSWER: &str = "2";
const MODEL: &str = "fixture-codex";
const RATE: Rates = Rates {
    uncached: 3,
    cache_read: 1,
    cache_write: 5,
    output: 7,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Splits {
    uncached: Option<u64>,
    cache_read: Option<u64>,
    cache_write: Option<u64>,
    output: Option<u64>,
}

#[derive(Serialize)]
struct Rates {
    uncached: u64,
    cache_read: u64,
    cache_write: u64,
    output: u64,
}

impl Splits {
    const UNKNOWN: Self = Self {
        uncached: None,
        cache_read: None,
        cache_write: None,
        output: None,
    };

    fn plus(self, other: Self) -> Self {
        let add = |left: Option<u64>, right: Option<u64>| left?.checked_add(right?);
        Self {
            uncached: add(self.uncached, other.uncached),
            cache_read: add(self.cache_read, other.cache_read),
            cache_write: add(self.cache_write, other.cache_write),
            output: add(self.output, other.output),
        }
    }

    fn fixture_cost(self) -> Option<u64> {
        Some(
            self.uncached? * RATE.uncached
                + self.cache_read? * RATE.cache_read
                + self.cache_write? * RATE.cache_write
                + self.output? * RATE.output,
        )
    }
}

struct Fixture {
    id: &'static str,
    worktree: &'static str,
    parent: Option<&'static str>,
    /// A cumulative-only fork fixture has no per-request counters.
    last: Option<[u64; 4]>,
}

impl Fixture {
    fn rollout(&self) -> String {
        let last = self.last.map(|[input, read, write, output]| {
            json!({
                "input_tokens": input + read + write,
                "cached_input_tokens": read,
                "cache_write_input_tokens": write,
                "output_tokens": output,
            })
        });
        let total = last.clone().unwrap_or_else(|| {
            json!({
                "input_tokens": 9_000, "cached_input_tokens": 8_000,
                "cache_write_input_tokens": 500, "output_tokens": 400,
            })
        });
        let receipt = json!({ "type": "token_count", "info": {
            "total_token_usage": total, "last_token_usage": last,
        }});
        [
            frame("session_meta", &json!({ "id": self.id, "cwd": self.worktree, "parent_thread_id": self.parent })),
            frame("turn_context", &json!({ "model": MODEL })),
            frame("event_msg", &json!({ "type": "user_message", "message": TASK })),
            frame("response_item", &json!({ "type": "message", "role": "assistant", "content": [{"type": "output_text", "text": ANSWER }] })),
            frame("event_msg", &receipt),
            frame("event_msg", &receipt),
        ].join("\n")
    }
}

fn frame(kind: &str, payload: &Value) -> String {
    json!({ "timestamp": "2026-11-08T10:00:00Z", "type": kind, "payload": payload }).to_string()
}

#[derive(Serialize)]
struct Contribution {
    worktree: &'static str,
    provenance: &'static str,
    splits: Splits,
    fictional_cost_units: Option<u64>,
}

#[derive(Serialize)]
struct Comparison {
    tactic: &'static str,
    cache: &'static str,
    contributions: Vec<Contribution>,
    split_total: Splits,
    fictional_cost_units: Option<u64>,
    correct: bool,
}

fn contribution(fixture: &Fixture) -> (Contribution, bool) {
    let rollout = fixture.rollout();
    let reader = tally(Source::Codex, &rollout);
    assert_eq!(reader.thread(), Some((fixture.id, fixture.parent)));
    let correct = rollout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .any(|value| {
            value["payload"]["role"] == "assistant"
                && value["payload"]["content"][0]["text"] == ANSWER
        });
    let splits = if fixture.parent.is_none() {
        fresh_session(&reader, &rollout, fixture.id)
    } else {
        Splits::UNKNOWN
    };
    let provenance = if fixture.parent.is_some() {
        "inherited baseline unverified"
    } else {
        "fresh session; recorded per-turn counters"
    };
    (
        Contribution {
            worktree: fixture.worktree,
            provenance,
            splits,
            fictional_cost_units: splits.fixture_cost(),
        },
        correct,
    )
}

fn fresh_session(reader: &Tally, rollout: &str, id: &str) -> Splits {
    let receipts: Vec<_> = rollout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|event| event["payload"]["type"] == "token_count")
        .map(|event| event["payload"]["info"]["last_token_usage"].clone())
        .collect();
    assert_ne!(receipts, [] as [Value; 0]);
    let reports = |field: &str| receipts.iter().all(|usage| usage[field].as_u64().is_some());
    let days = days_of(reader, id);
    assert_eq!(days.len(), 1);
    assert_eq!(days[0].models.len(), 1);
    assert_eq!(days[0].models[0].model, MODEL);
    let Tokens {
        input,
        cache_read,
        cache_write,
        output,
    } = days[0].models[0].tokens;
    Splits {
        uncached: (reports("input_tokens")
            && reports("cached_input_tokens")
            && reports("cache_write_input_tokens"))
        .then_some(input),
        cache_read: reports("cached_input_tokens").then_some(cache_read),
        cache_write: reports("cache_write_input_tokens").then_some(cache_write),
        output: reports("output_tokens").then_some(output),
    }
}

fn compare(tactic: &'static str, cache: &'static str, fixtures: &[Fixture]) -> Comparison {
    let (contributions, answers): (Vec<_>, Vec<_>) = fixtures.iter().map(contribution).unzip();
    let split_total = contributions
        .iter()
        .map(|item| item.splits)
        .reduce(Splits::plus)
        .expect("at least one session contributes");
    Comparison {
        tactic,
        cache,
        contributions,
        split_total,
        fictional_cost_units: split_total.fixture_cost(),
        correct: answers.into_iter().all(|answer| answer),
    }
}

fn fixtures(cache: &'static str, inputs: [[u64; 4]; 3]) -> [Comparison; 3] {
    let parent = "/fixture/worktrees/parent";
    let child = "/fixture/worktrees/fresh-child";
    [
        compare(
            "direct",
            cache,
            &[Fixture {
                id: "direct",
                worktree: parent,
                parent: None,
                last: Some(inputs[0]),
            }],
        ),
        compare(
            "fresh_worktree_child",
            cache,
            &[
                Fixture {
                    id: "handoff",
                    worktree: parent,
                    parent: None,
                    last: Some(inputs[1]),
                },
                Fixture {
                    id: "fresh-child",
                    worktree: child,
                    parent: None,
                    last: Some(inputs[2]),
                },
            ],
        ),
        compare(
            "native_fork",
            cache,
            &[
                Fixture {
                    id: "fork-source",
                    worktree: parent,
                    parent: None,
                    last: Some(inputs[1]),
                },
                Fixture {
                    id: "fork-child",
                    worktree: parent,
                    parent: Some("fork-source"),
                    last: None,
                },
            ],
        ),
    ]
}

#[test]
fn th85_compares_direct_fresh_worktree_and_native_fork_without_inventing_usage() {
    let cold = fixtures(
        "cold",
        [[300, 0, 100, 90], [180, 0, 40, 34], [120, 0, 60, 56]],
    );
    let warm = fixtures(
        "warm",
        [[75, 500, 20, 90], [90, 200, 5, 34], [100, 80, 50, 56]],
    );
    assert!(cold.iter().chain(&warm).all(|case| case.correct));
    assert_eq!(
        cold[0].split_total, cold[1].split_total,
        "same cold fixture budget across handoff"
    );
    assert_eq!(
        cold[0].split_total,
        Splits {
            uncached: Some(300),
            cache_read: Some(0),
            cache_write: Some(100),
            output: Some(90)
        },
        "replayed usage receipt counts once"
    );
    assert_eq!(
        warm[1].split_total,
        Splits {
            uncached: Some(190),
            cache_read: Some(280),
            cache_write: Some(55),
            output: Some(90)
        }
    );
    assert_ne!(warm[0].fictional_cost_units, warm[1].fictional_cost_units);
    assert_eq!(cold[2].split_total, Splits::UNKNOWN);
    assert_eq!(warm[2].fictional_cost_units, None);
    assert!(
        warm[2].contributions[0].fictional_cost_units.is_some(),
        "known parent accounted separately"
    );
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "kind": "synthetic_fixture",
            "model": MODEL,
            "task": "count_active_jobs",
            "fictional_rate_units_per_token": RATE,
            "elapsed": null,
            "vendor_cost": null,
            "comparisons": cold.into_iter().chain(warm).collect::<Vec<_>>(),
        }))
        .expect("the comparison report serializes")
    );
}
