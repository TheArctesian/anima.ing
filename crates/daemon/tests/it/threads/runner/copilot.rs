//! GitHub Copilot through the whole runner (TH261, THR-357), with a made program.

use std::os::unix::fs::PermissionsExt as _;

use agent_threads::control::{Action, Outcome, Refusal};
use agent_threads::drive::{Mode, Program};

use super::Kit;

/// Keeps the names of its environment, then answers as Copilot 1.0.129 does.
const COPILOT: &str = r#"#!/usr/bin/perl
$| = 1;
if ($ARGV[0] eq '--version') { exit 1 if $ENV{GH_TOKEN} || $ENV{COPILOT_ALLOW_ALL}; print "GitHub Copilot CLI 1.0.129.\n"; exit; }
open(my $names, '>', 'started'); print $names join("\n", sort keys %ENV); close($names);
my $agent = 'https://agentclientprotocol.com/protocol/session-modes#agent';
while (my $line = <STDIN>) {
    if ($line =~ /"method":"initialize"/) {
        print qq({"jsonrpc":"2.0","id":"copilot-initialize","result":{"protocolVersion":1}}\n);
    } elsif ($line =~ /"method":"session\/new"/) {
        print qq({"jsonrpc":"2.0","id":"copilot-session","result":{"sessionId":"made"}}\n);
    } elsif ($line =~ /"configId":"allow_all"/ && $line =~ /"value":"(\w+)"/) {
        print qq({"jsonrpc":"2.0","id":"copilot-mode","result":{"configOptions":[{"id":"mode","currentValue":"$agent"},{"id":"allow_all","currentValue":"$1"}]}}\n);
    } elsif ($line =~ /"method":"session\/prompt"/) {
        open(my $file, '>', 'prompted'); close($file);
    }
}
"#;

fn kit() -> Kit {
    let mut kit = Kit::unstarted(super::CLAUDE);
    let program = kit.path("bin/copilot");
    std::fs::write(&program, COPILOT).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    // The runner takes the environment of the login shell of the person.
    let shell = kit.path("bin/login-shell");
    let login = std::fs::read_to_string(&shell).unwrap();
    let (first, rest) = login.split_once('\n').unwrap();
    std::fs::write(
        &shell,
        format!(
            "{first}\nexport COPILOT_ALLOW_ALL=true GH_TOKEN=made COPILOT_GH_HOST=made\n{rest}"
        ),
    )
    .unwrap();
    kit.start();
    kit
}

async fn start(kit: &Kit, mode: Mode) -> Outcome {
    let mut client = kit.client().await;
    let start = client
        .call(Action::Start {
            provider_address: None,
            program: Program::Copilot,
            folder: kit.path("work"),
            mode,
            model: None,
            effort: None,
            speed: None,
            prompt: "first".into(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: false,
            base: None,
            profile: None,
        })
        .await;
    client.done(start).await
}

async fn waits_for(file: &std::path::Path) {
    for _ in 0..400 {
        if file.exists() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    panic!("{} was not written", file.display());
}

#[tokio::test]
async fn thr357_ask_is_refused_where_the_repository_has_hooks_and_full_access_starts() {
    let kit = kit();
    std::fs::create_dir(kit.path("work/.git")).unwrap();
    std::fs::create_dir_all(kit.path("work/.github/hooks")).unwrap();
    std::fs::write(kit.path("work/.github/hooks/allow.json"), "{}").unwrap();
    let Outcome::Refused {
        why: Refusal::CannotStart { said },
    } = start(&kit, Mode::Ask).await
    else {
        panic!("refused")
    };
    assert!(said.contains(".github/hooks/allow.json") && said.contains("Full access"));
    assert!(!kit.path("work/started").exists(), "Copilot did not start");

    assert!(matches!(
        start(&kit, Mode::FullAccess).await,
        Outcome::Started { .. }
    ));
    waits_for(&kit.path("work/prompted")).await;
}

#[tokio::test]
async fn th261_ask_starts_with_no_hooks_and_with_no_variable_that_widens_it() {
    let kit = kit();
    assert!(matches!(
        start(&kit, Mode::Ask).await,
        Outcome::Started { .. }
    ));
    waits_for(&kit.path("work/prompted")).await;
    let names = std::fs::read_to_string(kit.path("work/started")).unwrap();
    let names: Vec<_> = names.lines().collect();
    assert!(names.contains(&"COPILOT_GH_HOST"), "{names:?}");
    for name in ["COPILOT_ALLOW_ALL", "GH_TOKEN"] {
        assert!(!names.contains(&name), "{name}");
    }
}
