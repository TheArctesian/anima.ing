//! `OpenCode` through the whole runner (TH262), with a made program.

use std::os::unix::fs::PermissionsExt as _;

use agent_threads::control::{Action, Outcome, Refusal};
use agent_threads::drive::{Mode, Program};

use super::Kit;

/// Keeps its environment, then answers as `OpenCode` 2.7.0 does.
const OPENCODE: &str = r#"#!/usr/bin/perl
$| = 1;
if ($ARGV[0] eq '--version') { print "opencode v2.7.0\n"; exit; }
open(my $env, '>', 'started'); print $env map { "$_=$ENV{$_}\n" } sort grep { /^OPENCODE_/ } keys %ENV; close($env);
my $options = '"configOptions":[{"id":"mode","currentValue":"build"}]';
while (my $line = <STDIN>) {
    if ($line =~ /"method":"initialize"/) {
        print qq({"jsonrpc":"2.0","id":"opencode-initialize","result":{"protocolVersion":1,"agentInfo":{"version":"2.7.0"}}}\n);
    } elsif ($line =~ /"method":"session\/new"/) {
        print qq({"jsonrpc":"2.0","id":"opencode-session","result":{"sessionId":"made",$options}}\n);
    } elsif ($line =~ /"configId":"mode"/) {
        print qq({"jsonrpc":"2.0","id":"opencode-mode","result":{$options}}\n);
    } elsif ($line =~ /"method":"session\/prompt"/) {
        rename('started', 'prompted');
    }
}
"#;

fn kit(program: &str) -> Kit {
    let mut kit = Kit::unstarted(super::CLAUDE);
    let path = kit.path("bin/opencode");
    std::fs::write(&path, program).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    // The runner takes the environment of the login shell of the person.
    let shell = kit.path("bin/login-shell");
    let login = std::fs::read_to_string(&shell).unwrap();
    let (first, rest) = login.split_once('\n').unwrap();
    std::fs::write(
        &shell,
        format!("{first}\nexport OPENCODE_CONFIG_CONTENT=made OPENCODE_API_KEY=made\n{rest}"),
    )
    .unwrap();
    std::fs::write(kit.path("work/AGENTS.md"), "Be short.").unwrap();
    kit.start();
    kit
}

async fn start(kit: &Kit, mode: Mode) -> Outcome {
    let mut client = kit.client().await;
    let start = client
        .call(Action::Start {
            provider_address: None,
            program: Program::Opencode,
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

/// The variables of `OpenCode` in a thread that got its prompt.
async fn variables(kit: &Kit) -> String {
    let file = kit.path("work/prompted");
    for _ in 0..400 {
        if let Ok(text) = std::fs::read_to_string(&file) {
            return text;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    panic!("no prompt came");
}

#[tokio::test]
async fn th262_ask_starts_with_the_rules_of_anima_and_the_instructions_of_the_repository() {
    let kit = kit(OPENCODE);
    assert!(matches!(
        start(&kit, Mode::Ask).await,
        Outcome::Started { .. }
    ));
    let variables = variables(&kit).await;
    assert!(variables.contains("OPENCODE_API_KEY=made"), "{variables}");
    assert!(variables.contains("OPENCODE_CONFIG_PROJECT_DISABLE=1"));
    assert!(variables.contains("work/AGENTS.md") && !variables.contains("CONTENT=made"));
}

#[tokio::test]
async fn th262_a_different_version_starts_in_full_access_only() {
    let kit = kit(&OPENCODE.replace("2.7.0", "2.6.0"));
    let Outcome::Refused {
        why: Refusal::CannotStart { said },
    } = start(&kit, Mode::Ask).await
    else {
        panic!("refused")
    };
    assert!(said.contains("2.6.0") && said.contains("Full access"));
    assert!(!kit.path("work/started").exists(), "OpenCode did not start");

    assert!(matches!(
        start(&kit, Mode::FullAccess).await,
        Outcome::Started { .. }
    ));
    let variables = variables(&kit).await;
    assert!(
        variables.contains("OPENCODE_DISABLE_FREE_MODELS=1"),
        "{variables}"
    );
    assert!(!variables.contains("PROJECT_DISABLE") && !variables.contains("permissions"));
}
