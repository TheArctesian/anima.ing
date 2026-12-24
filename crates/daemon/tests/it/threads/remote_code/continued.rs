//! A start of the hub that continues a session (TH209, K10 Section 6.5, R-770): the
//! daemon resumes only a session of its own list in the folder of the start, with the
//! environment of a new start, and refuses each other one before the program starts.

use std::time::Duration;

use super::fixture::{Continued, fixture_continuing};
use super::json;
use super::races::{no_child, refusal_line};

/// A session of Claude Code that Anima did not start.
const SESSION: &str = "4f1d2c3b-0000-4000-8000-00000000c1a0";

/// A made Claude Code that writes its environment and then its arguments in its folder.
const RECORDING: &str = r#"#!/usr/bin/perl
$| = 1;
open(my $env, ">", "env.txt") or die "env"; print $env map { "$_=$ENV{$_}\n" } sort keys %ENV; close($env);
open(my $args, ">", "args.tmp") or die "args"; print $args join("\n", @ARGV), "\n"; close($args);
rename("args.tmp", "args") or die "rename";
while (my $line = <STDIN>) {
    if ($line =~ /"type":"user"/) {
        print qq({"type":"system","subtype":"session_state_changed","state":"idle"}\n);
    }
}
"#;

#[tokio::test]
async fn th209_a_listed_session_resumes_by_its_id_with_no_anima_environment() {
    let (_kit, _home, folder, _hub, serving) = fixture_continuing(Continued {
        claude: RECORDING,
        parameters: json!({ "session": SESSION }),
        listed: Some(SESSION),
        takes_work: true,
    })
    .await;
    let args = folder.join("args");
    tokio::time::timeout(Duration::from_secs(60), async {
        while !args.exists() {
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
    })
    .await
    .expect("the program should start");
    let given: Vec<String> = std::fs::read_to_string(&args)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let resume = given.iter().position(|arg| arg == "--resume");
    assert_eq!(
        resume.and_then(|at| given.get(at + 1)).map(String::as_str),
        Some(SESSION),
        "{given:?}"
    );
    assert!(!given.iter().any(|arg| arg == "--session-id"), "{given:?}");
    let env = std::fs::read_to_string(folder.join("env.txt")).unwrap();
    // The login shell of the fixture exports `ANIMA_LEAK` (R-771, item 4).
    assert!(!env.contains("ANIMA_"), "no name of Anima: {env}");
    assert!(env.contains("LOGIN_ONLY=yes\n"), "{env}");
    serving.abort();
}

#[tokio::test]
async fn th209_a_session_that_the_list_does_not_hold_is_refused_before_the_program_starts() {
    let (_kit, home, folder, hub, serving) = fixture_continuing(Continued {
        claude: RECORDING,
        parameters: json!({ "session": SESSION }),
        listed: None,
        takes_work: true,
    })
    .await;
    no_child(&hub, &folder, "refused").await;
    assert!(!folder.join("args").exists(), "the program started");
    refusal_line(&home, &["hub start refused: session unknown here"]).await;
    serving.abort();
}

#[tokio::test]
async fn th209_an_unattended_start_with_takes_work_off_is_refused() {
    let continued = Continued {
        claude: RECORDING,
        parameters: json!({ "unattended": true }),
        listed: None,
        takes_work: false,
    };
    let (_kit, home, folder, hub, serving) = fixture_continuing(continued).await;
    no_child(&hub, &folder, "refused").await;
    assert!(hub.0.lock().unwrap().lost_refusal.is_some());
    assert!(!folder.join("args").exists(), "the program started");
    refusal_line(&home, &["hub start refused: this machine takes no work"]).await;
    serving.abort();
}
