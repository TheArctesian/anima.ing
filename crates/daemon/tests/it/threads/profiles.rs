//! The account profiles of the programs through the socket of the runner (R-784, AU-16): a
//! profile is added and kept across a restart of the runner, a thread reads only the folder of
//! its profile, each profile reports its own account, and an unknown handle refuses the start.

use agent_threads::control::{Action, Outcome, ProfileRow, Refusal, USUAL};
use agent_threads::drive::{Mode, Program};

use super::runner::{Client, Kit};

/// A made Claude Code whose account is named for the folder that `CLAUDE_CONFIG_DIR` gives it:
/// `claude-work@example.com` for `<home>/claude-work`, `usual@example.com` with no variable.
const CLAUDE_PROFILES: &str = r#"#!/usr/bin/perl
$| = 1;
my $sid = "none";
for my $i (0 .. $#ARGV) { $sid = $ARGV[$i + 1] if $ARGV[$i] eq "--session-id"; }
my $who = "usual";
$who = $1 if defined $ENV{CLAUDE_CONFIG_DIR} && $ENV{CLAUDE_CONFIG_DIR} =~ m{([^/]+)$};
print qq({"type":"system","subtype":"init","session_id":"$sid","model":"made","permissionMode":"default"}\n);
while (my $line = <STDIN>) {
    if ($line =~ /"subtype":"initialize"/ && $line =~ /"request_id":"([^"]+)"/) {
        print qq({"type":"control_response","response":{"subtype":"success","request_id":"$1","response":{"models":[],"account":{"email":"$who\@example.com","organization":"Made"}}}}\n);
    } elsif ($line =~ /"type":"user"/) {
        print qq({"type":"result","subtype":"success","is_error":false,"result":"done","terminal_reason":"completed","usage":{"input_tokens":1,"output_tokens":1}}\n);
    }
}
"#;

fn start(kit: &Kit, profile: Option<&str>) -> Action {
    Action::Start {
        provider_address: None,
        program: Program::ClaudeCode,
        folder: kit.path("work"),
        mode: Mode::FullAccess,
        model: None,
        effort: None,
        speed: None,
        prompt: "Say hello".to_owned(),
        program_path: None,
        draft: None,
        attachments: Vec::new(),
        worktree: false,
        base: None,
        profile: profile.map(str::to_owned),
    }
}

async fn ask(client: &mut Client, action: Action) -> Outcome {
    let id = client.call(action).await;
    client.done(id).await
}

async fn profiles(client: &mut Client) -> Vec<ProfileRow> {
    let Outcome::Profiles { profiles } = ask(client, Action::Profiles).await else {
        panic!("profiles");
    };
    profiles
}

/// The profile handle and the address of each account of Claude Code, once `wanted` are there.
async fn claude_accounts(client: &mut Client, wanted: usize) -> Vec<(Option<String>, String)> {
    for _ in 0..200 {
        let Outcome::Accounts { accounts } = ask(client, Action::Accounts).await else {
            panic!("accounts");
        };
        let mut rows: Vec<_> = accounts
            .into_iter()
            .filter(|row| row.program == Program::ClaudeCode)
            .filter_map(|row| Some((row.profile, row.facts.name?.reveal().to_owned())))
            .collect();
        if rows.len() >= wanted {
            rows.sort();
            return rows;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("the accounts of the profiles did not come");
}

/// Adds the profile `work` of Claude Code in `<home>/claude-work`, and makes it the default.
async fn add_work(kit: &Kit, client: &mut Client) {
    let added = ask(
        client,
        Action::AddProfile {
            program: Program::ClaudeCode,
            handle: "work".to_owned(),
            description: Some("The account of work".to_owned()),
            folder: kit.path("claude-work"),
        },
    )
    .await;
    assert!(matches!(added, Outcome::Profiles { .. }), "{added:?}");
    let chosen = ask(
        client,
        Action::DefaultProfile {
            program: Program::ClaudeCode,
            handle: "work".to_owned(),
        },
    )
    .await;
    assert!(matches!(chosen, Outcome::Profiles { .. }), "{chosen:?}");
}

#[tokio::test]
async fn au16_r784_a_profile_is_checked_made_and_kept_as_the_default() {
    let mut kit = Kit::with(CLAUDE_PROFILES);
    let mut client = kit.client().await;
    add_work(&kit, &mut client).await;
    assert!(
        kit.path("claude-work").is_dir(),
        "the runner makes the folder"
    );

    let again = ask(
        &mut client,
        Action::AddProfile {
            program: Program::ClaudeCode,
            handle: "work".to_owned(),
            description: None,
            folder: kit.path("claude-other"),
        },
    )
    .await;
    assert!(
        matches!(
            again,
            Outcome::Refused {
                why: Refusal::Profile { .. }
            }
        ),
        "a handle of a program is its own: {again:?}"
    );
    let refused = ask(&mut client, start(&kit, Some("home"))).await;
    assert_eq!(
        refused,
        Outcome::Refused {
            why: Refusal::UnknownProfile
        },
        "an unknown handle never falls back on a different account"
    );

    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let rows = profiles(&mut client).await;
    let work = rows
        .iter()
        .find(|row| row.program == Program::ClaudeCode && row.handle == "work")
        .expect("kept in the record across a restart");
    assert!(work.default);
    assert_eq!(work.description.as_deref(), Some("The account of work"));
    assert!(
        rows.iter()
            .any(|row| row.program == Program::ClaudeCode && row.handle == USUAL && !row.default)
    );
}

#[tokio::test]
async fn au16_r784_each_thread_reads_only_the_folder_of_its_profile_and_reports_its_account() {
    let kit = Kit::with(CLAUDE_PROFILES);
    let mut client = kit.client().await;
    add_work(&kit, &mut client).await;

    let Outcome::Started {
        thread: on_work, ..
    } = ask(&mut client, start(&kit, None)).await
    else {
        panic!("a start with the default profile");
    };
    let Outcome::Started { thread: usual, .. } = ask(&mut client, start(&kit, Some(USUAL))).await
    else {
        panic!("a start in the usual folder");
    };
    let Outcome::Threads { threads, .. } = ask(&mut client, Action::List).await else {
        panic!("threads");
    };
    let profile_of = |id| {
        threads
            .iter()
            .find(|row| row.id == id)
            .and_then(|row| row.profile.clone())
    };
    assert_eq!(profile_of(on_work).as_deref(), Some("work"));
    assert_eq!(profile_of(usual), None);

    assert_eq!(
        claude_accounts(&mut client, 2).await,
        [
            (None, "usual@example.com".to_owned()),
            (
                Some("work".to_owned()),
                "claude-work@example.com".to_owned()
            ),
        ],
        "each program reads only the folder of its profile, and each profile has its account"
    );
}
