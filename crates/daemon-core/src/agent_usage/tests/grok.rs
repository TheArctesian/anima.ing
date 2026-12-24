use proptest::prelude::*;

use super::{MARKER, assert_no_marker, days_of, tally};
use crate::agent_usage::{Source, Tally, Tokens, grok_working_folder};

/// A session of Grok 1.0.106 as `updates.jsonl` writes it, with the text fields of each kind of
/// update; the numbers are measured shapes, not a real session.
const SESSION: &str = r#"{"timestamp":1795206900,"method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"user_message_chunk","content":{"type":"text","text":"Fix the MARKER-7f3a9c-SECRET bug"}},"_meta":{"agentTimestampMs":1795206900100}}}
{"timestamp":1795206901,"method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"agent_thought_chunk","content":{"type":"text","text":"MARKER-7f3a9c-SECRET"}}}}
{"timestamp":1795206902,"method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"tool_call","toolCallId":"MARKER-7f3a9c-SECRET","title":"cat MARKER-7f3a9c-SECRET","rawInput":{"command":"MARKER-7f3a9c-SECRET"}}}}
{"timestamp":1795206903,"method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"tool_call_update","toolCallId":"MARKER-7f3a9c-SECRET","rawOutput":"MARKER-7f3a9c-SECRET"}}}
{"timestamp":1795206943,"method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"turn_completed","prompt_id":"MARKER-7f3a9c-SECRET","stop_reason":"end_turn","usage":{"inputTokens":20296,"outputTokens":87,"totalTokens":20383,"cachedReadTokens":1664,"cacheCreationTokens":30,"reasoningTokens":27,"modelCalls":1,"apiDurationMs":2768,"costUsdTicks":386180000,"modelUsage":{"grok-4.7-build":{"inputTokens":20000,"outputTokens":80,"cachedReadTokens":1600,"cacheCreationTokens":30},"grok-4.7-mini":{"inputTokens":296,"outputTokens":7,"cachedReadTokens":64,"cacheCreationTokens":0},"":{"inputTokens":5,"outputTokens":5},"grok-quiet":{"inputTokens":0,"outputTokens":0,"cachedReadTokens":0,"cacheCreationTokens":0}},"numTurns":1},"elapsed_ms":4998},"_meta":{"eventId":"MARKER-7f3a9c-SECRET","agentTimestampMs":1795206943259}}}
not json MARKER-7f3a9c-SECRET
{"timestamp":"yesterday","params":{"sessionId":"s1","update":{"sessionUpdate":"turn_completed","usage":{"inputTokens":99,"outputTokens":99}}}}
{"timestamp":1795206950,"params":{"sessionId":"s1","update":{"sessionUpdate":"turn_completed","usage":{"inputTokens":"MARKER-7f3a9c-SECRET"}}}}
"#;

#[test]
fn au_20_a_grok_session_gives_one_prompt_for_each_turn_and_the_tokens_of_each_model() {
    let tally = tally(Source::Grok, SESSION);
    let days = days_of(&tally, "s1");
    assert_eq!(days.len(), 1);
    let day = &days[0];
    assert_eq!(day.source, Source::Grok);
    assert_eq!(day.day.to_string(), "2026-11-20");
    assert_eq!(
        (day.prompts, day.tool_calls),
        (1, 1),
        "the turn that completed and its one tool call; a chunk and an update are not counted"
    );
    let names: Vec<&str> = day.models.iter().map(|one| one.model.as_str()).collect();
    assert_eq!(
        names,
        ["grok-4.7-build", "grok-4.7-mini"],
        "a model with no name and a model with no tokens are left out"
    );
    assert_eq!(
        day.models[0].tokens,
        Tokens {
            input: 20000 - 1600 - 30,
            output: 80,
            cache_read: 1600,
            cache_write: 30,
        },
        "the input leaves out the cache reads and writes"
    );
    assert_eq!(day.started_at.to_rfc3339(), "2026-11-20T20:35:00+00:00");
    assert_eq!(
        day.ended_at.to_rfc3339(),
        "2026-11-20T20:35:43+00:00",
        "a line whose time or usage does not read adds nothing"
    );
}

#[test]
fn au_20_no_text_of_a_grok_session_is_kept_or_sent() {
    let tally = tally(Source::Grok, SESSION);
    assert_no_marker(&tally, "s1");
}

#[test]
fn au_20_a_turn_that_names_no_model_gives_its_totals_under_grok() {
    let line = r#"{"timestamp":1795206943,"params":{"update":{"sessionUpdate":"turn_completed","usage":{"inputTokens":100,"outputTokens":7,"cachedReadTokens":120,"cacheCreationTokens":0}}}}
{"timestamp":1795206944,"params":{"update":{"sessionUpdate":"turn_completed","usage":{"inputTokens":10,"outputTokens":3,"modelUsage":{}}}}}"#;
    let days = days_of(&tally(Source::Grok, line), "s1");
    assert_eq!(days[0].prompts, 2);
    assert_eq!(days[0].models.len(), 1);
    assert_eq!(days[0].models[0].model, "grok");
    assert_eq!(
        days[0].models[0].tokens,
        Tokens {
            input: 10,
            output: 10,
            cache_read: 120,
            cache_write: 0,
        },
        "an input smaller than its cache reads counts 0, not a negative"
    );
}

#[test]
fn au_20_a_time_in_seconds_and_a_time_in_milliseconds_give_the_same_day() {
    let seconds = r#"{"timestamp":1795206943,"params":{"update":{"sessionUpdate":"turn_completed","usage":{"outputTokens":1}}}}"#;
    let millis = r#"{"timestamp":1795206943259,"params":{"update":{"sessionUpdate":"turn_completed","usage":{"outputTokens":1}}}}"#;
    let meta = r#"{"timestamp":1,"params":{"update":{"sessionUpdate":"turn_completed","usage":{"outputTokens":1}},"_meta":{"agentTimestampMs":1795206943259}}}"#;
    for line in [seconds, millis, meta] {
        let days = days_of(&tally(Source::Grok, line), "s1");
        assert_eq!(days.len(), 1, "{line}");
        assert_eq!(days[0].started_at.to_rfc3339(), "2026-11-20T20:35:43+00:00");
    }
}

#[test]
fn au_20_a_turn_with_no_tokens_counts_its_prompt_and_no_model() {
    let line = r#"{"timestamp":1795206943,"params":{"update":{"sessionUpdate":"turn_completed","usage":{"inputTokens":0,"outputTokens":0}}}}
{"timestamp":1795206944,"params":{"update":{"sessionUpdate":"turn_completed"}}}"#;
    let days = days_of(&tally(Source::Grok, line), "s1");
    assert_eq!(days[0].prompts, 2);
    assert_eq!(days[0].models.len(), 0, "no model of a turn with no tokens");
}

#[test]
fn au_20_the_name_of_a_grok_folder_gives_its_working_folder() {
    assert_eq!(
        grok_working_folder("%2Fhome%2Fme%2Fapp").as_deref(),
        Some("/home/me/app")
    );
    assert_eq!(
        grok_working_folder("%2fUsers%2fme%2fcaf%C3%A9").as_deref(),
        Some("/Users/me/café")
    );
    for name in [
        "home%2Fme",
        "%2Fhome%2",
        "%2Fhome%zz",
        "%2Fhome%00me",
        "%2F%FF",
        "",
    ] {
        assert_eq!(grok_working_folder(name), None, "{name}");
    }
}

#[test]
fn au_20_a_grok_file_counts_with_the_folder_that_the_reader_names() {
    let mut tally = Tally::new(Source::Grok);
    tally.name_folder("/home/me/app");
    tally.feed(SESSION.lines().next().expect("a line").as_bytes());
    assert_eq!(tally.cwd(), Some("/home/me/app"));
    assert_eq!(
        tally.thread(),
        None,
        "the folder of the file names the session"
    );
    assert!(!format!("{:?}", tally.days()).contains(MARKER));
}

proptest! {
    #[test]
    fn au_20_the_grok_reader_takes_any_line(line in proptest::collection::vec(any::<u8>(), 0..256)) {
        let mut tally = Tally::new(Source::Grok);
        tally.feed(&line);
    }

    #[test]
    fn au_20_the_grok_reader_takes_any_values(
        kind in "turn_completed|tool_call|x",
        text in "\\PC{0,40}",
        tokens in any::<u64>(),
        at in any::<i64>(),
    ) {
        let line = serde_json::json!({
            "timestamp": at,
            "params": { "sessionId": text, "update": { "sessionUpdate": kind,
                "usage": { "inputTokens": tokens, "outputTokens": tokens, "cachedReadTokens": tokens,
                    "modelUsage": { text.clone(): { "outputTokens": tokens, "cacheCreationTokens": tokens } } } } }
        });
        let mut tally = Tally::new(Source::Grok);
        tally.feed(line.to_string().as_bytes());
        tally.feed(line.to_string().as_bytes());
        for day in tally.days().values() {
            prop_assert!(day.models.values().all(|tokens| tokens.fits()));
            prop_assert!(day.models.keys().all(|model| crate::agent_usage::is_model(model)));
        }
    }

    #[test]
    fn au_20_any_folder_name_decodes_to_an_absolute_folder_or_none(name in "\\PC{0,64}") {
        if let Some(folder) = grok_working_folder(&name) {
            prop_assert!(std::path::Path::new(&folder).is_absolute());
            prop_assert!(!folder.contains('\0'));
        }
    }
}
