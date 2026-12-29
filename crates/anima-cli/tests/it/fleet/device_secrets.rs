//! `anima device credential` and `anima device trust` (CMD-014, CMD-025).

use std::path::PathBuf;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::kit::fake_hub::{FakeHub, data, refusal};

const TOKEN: &str = "login-token-for-device-secret-tests";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const PASSWORD: &str = "correct-horse-battery-staple-9x";
const KEY: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAAbm9uZQ\n-----END OPENSSH PRIVATE KEY-----\n";
const PASSPHRASE: &str = "key-passphrase-in-a-file-77";

fn secret_file(contents: &str, mode: u32) -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("secret");
    std::fs::write(&path, contents).expect("a file");
    crate::kit::file_access::mode(&path, mode);
    (dir, path)
}

fn ssh_stored(stored: bool) -> Value {
    data(json!({ "setSshCredential": {
        "enabled": true, "port": 22, "username": "operator", "credentialStored": stored,
    }}))
}

#[tokio::test]
async fn cmd_025_an_ssh_password_from_a_file_reaches_the_hub_and_nothing_printed() {
    let hub = FakeHub::start().await;
    hub.answer("SshCredentialSet", ssh_stored(true));
    let (_dir, path) = secret_file(&format!("{PASSWORD}\n"), 0o600);
    let path = path.to_str().expect("a path");
    for json_flag in [false, true] {
        let json = if json_flag { "--json" } else { "" };
        let line = format!("device credential set ssh {DEVICE} --from-file {path} {json}");
        let run = hub.operator(TOKEN).run(&line).await;
        run.succeeds();
        run.assert_never_shows(PASSWORD);
        run.assert_never_shows(TOKEN);
        assert!(run.stdout.contains("stored") || run.json()["credentialStored"] == true);
    }
    let sent = hub.sent("SshCredentialSet");
    assert_eq!(sent["deviceId"], DEVICE);
    assert_eq!(
        sent["credential"],
        json!({ "password": PASSWORD }),
        "the line break is not part of it"
    );
}

#[tokio::test]
async fn cmd_025_a_password_from_standard_input_and_a_hub_refusal_never_show_it() {
    let hub = FakeHub::start().await;
    hub.answer(
        "RdpCredentialSet",
        refusal("VALIDATION", "The credential was refused."),
    );
    let run = hub
        .operator(TOKEN)
        .run_with_input(
            &format!("device credential set rdp {DEVICE} --from-file -"),
            &format!("{PASSWORD}\r\n"),
        )
        .await;
    run.exits(2);
    run.says("The credential was refused.");
    run.assert_never_shows(PASSWORD);
    assert_eq!(
        hub.sent("RdpCredentialSet")["credential"],
        json!({ "password": PASSWORD })
    );
}

#[tokio::test]
async fn cmd_025_a_private_key_and_its_passphrase_go_as_the_one_of_input() {
    let hub = FakeHub::start().await;
    hub.answer("SshCredentialSet", ssh_stored(true));
    let (_key_dir, key) = secret_file(KEY, 0o600);
    let (_phrase_dir, phrase) = secret_file(PASSPHRASE, 0o600);
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "device credential set ssh {DEVICE} --private-key --from-file {} --passphrase-file {}",
            key.to_str().expect("a path"),
            phrase.to_str().expect("a path")
        ))
        .await;
    run.succeeds();
    run.assert_never_shows(PASSPHRASE);
    run.assert_never_shows("b3BlbnNzaC1rZXktdjEAAAAAbm9uZQ");
    assert_eq!(
        hub.sent("SshCredentialSet")["credential"],
        json!({ "privateKey": { "key": KEY, "passphrase": PASSPHRASE } })
    );
}

#[tokio::test]
async fn cmd_025_a_file_others_can_read_is_refused_without_reading_it_out() {
    let hub = FakeHub::start().await;
    let (_dir, path) = secret_file(PASSWORD, 0o644);
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "device credential set vnc {DEVICE} --from-file {}",
            path.to_str().expect("a path")
        ))
        .await;
    run.exits(1);
    crate::kit::file_access::assert_refused(&run.stderr);
    run.assert_never_shows(PASSWORD);
    assert!(
        hub.seen()
            .iter()
            .all(|seen| seen.operation != "VncCredentialSet")
    );
}

#[tokio::test]
async fn cmd_023_without_a_terminal_a_secret_must_come_from_a_file() {
    let hub = FakeHub::start().await;
    let run = hub
        .operator(TOKEN)
        .run(&format!("device credential set rdp {DEVICE}"))
        .await;
    run.exits(2);
    run.says("--from-file");

    let run = hub
        .operator(TOKEN)
        .run(&format!("device credential set ssh {DEVICE} --private-key"))
        .await;
    run.exits(2);
    run.says("--from-file");
    assert!(
        hub.seen()
            .iter()
            .all(|seen| !seen.operation.contains("Credential"))
    );
}

#[tokio::test]
async fn cmd_024_clearing_a_credential_needs_yes() {
    let protocols = [
        ("ssh", "SshCredentialClear", "clearSshCredential", 2222),
        ("rdp", "RdpCredentialClear", "clearRdpCredential", 3390),
        ("vnc", "VncCredentialClear", "clearVncCredential", 5901),
    ];
    for (protocol, operation, field, port) in protocols {
        let hub = FakeHub::start().await;
        hub.answer(
            operation,
            data(json!({ field: {
                "enabled": true, "port": port, "username": "operator", "credentialStored": false,
            }})),
        );
        let clear = format!("device credential clear {protocol} {DEVICE}");
        let run = hub.operator(TOKEN).run(&clear).await;
        run.exits(2);
        run.says("--yes");
        assert_eq!(hub.operations(), Vec::<String>::new(), "{protocol}");

        let run = hub.operator(TOKEN).run(&format!("{clear} --yes")).await;
        run.succeeds();
        run.prints(&[&protocol.to_uppercase(), &port.to_string(), "none"]);
        assert_eq!(hub.operations(), [operation]);
        assert_eq!(hub.sent(operation), json!({ "deviceId": DEVICE }));
    }
}
