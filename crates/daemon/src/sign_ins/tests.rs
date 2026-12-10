//! The switch, the checks of the login file and the answer to a request (K8 Sections 14.1 to
//! 14.4): hostile files give a state and never their bytes.

use std::collections::BTreeSet;

use daemon_core::wire::{SignInCopyState, SignInCopySwitch, SignInRequest};
use uuid::Uuid;

use super::{Place, Program, answer, copy_switch, switch};
use crate::cli::{CliError, Command, parse};

const LINUX: Place = Place {
    macos: false,
    system_unit: false,
};

fn request(program: &str) -> SignInRequest {
    SignInRequest {
        request: Uuid::from_u128(7),
        program: program.to_owned(),
    }
}

fn both() -> BTreeSet<Program> {
    Program::ALL.into_iter().collect()
}

#[test]
fn od_thr145_the_switch_names_only_programs_that_the_daemon_knows() {
    let read = switch::permitted_in(br#"{"programs":["codex","grok","../x","codex"]}"#);
    assert_eq!(read, BTreeSet::from([Program::Codex]));
    for broken in [
        &b""[..],
        b"{",
        b"[]",
        br#"{"programs":"codex"}"#,
        b"\xff\xfe",
    ] {
        assert!(switch::permitted_in(broken).is_empty());
    }
    let mut long = br#"{"programs":["codex"],"pad":""#.to_vec();
    long.extend(std::iter::repeat_n(b'x', 4096));
    long.extend(br#""}"#);
    assert!(
        switch::permitted_in(&long).is_empty(),
        "a file past 4 KiB names no program"
    );
}

/// A deterministic fuzz of the switch parser: any bytes give a set of known programs, and a
/// program only when the bytes are JSON.
#[test]
fn od_thr145_any_bytes_give_known_programs_or_none() {
    let seed = br#"{"programs":["claude_code","codex"]}"#;
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    for _ in 0..20_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let mut bytes = seed.to_vec();
        let at = usize::try_from(state % seed.len() as u64).unwrap();
        bytes[at] = u8::try_from(state >> 56).unwrap();
        if state & 1 == 0 {
            bytes.truncate(at);
        }
        let read = switch::permitted_in(&bytes);
        assert!(read.is_subset(&both()));
        if !read.is_empty() {
            assert!(serde_json::from_slice::<serde_json::Value>(&bytes).is_ok());
        }
    }
}

#[cfg(unix)]
#[test]
fn od_thr145_allow_and_deny_keep_the_other_program() {
    use std::os::unix::fs::PermissionsExt as _;
    let folder = tempfile::tempdir().unwrap();
    assert!(
        switch::permitted(folder.path()).is_empty(),
        "no file: no program"
    );
    switch::set(folder.path(), Program::Codex, true).unwrap();
    switch::set(folder.path(), Program::ClaudeCode, true).unwrap();
    assert_eq!(switch::permitted(folder.path()), both());
    switch::set(folder.path(), Program::ClaudeCode, false).unwrap();
    assert_eq!(
        switch::permitted(folder.path()),
        BTreeSet::from([Program::Codex])
    );
    let file = folder.path().join(switch::FILE);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        switch::permitted(folder.path()).is_empty(),
        "a file others can read names none"
    );
}

#[test]
fn k8_14_2_unsupported_comes_before_the_switch() {
    let mac = Place {
        macos: true,
        system_unit: false,
    };
    let system = Place {
        macos: false,
        system_unit: true,
    };
    let codex = BTreeSet::from([Program::Codex]);
    assert_eq!(
        copy_switch(Program::Codex, &codex, LINUX),
        SignInCopySwitch::Permitted
    );
    assert_eq!(
        copy_switch(Program::ClaudeCode, &codex, LINUX),
        SignInCopySwitch::Off
    );
    assert_eq!(
        copy_switch(Program::ClaudeCode, &both(), mac),
        SignInCopySwitch::Unsupported
    );
    assert_eq!(
        copy_switch(Program::Codex, &both(), mac),
        SignInCopySwitch::Permitted
    );
    assert_eq!(
        copy_switch(Program::Codex, &both(), system),
        SignInCopySwitch::Unsupported
    );
}

#[test]
fn k8_14_4_the_switch_is_read_before_the_file_and_the_file_only_when_permitted() {
    let device = Uuid::from_u128(1);
    let never = |_| -> Result<_, SignInCopyState> { panic!("the file was read") };
    let off = answer((device, &request("codex")), &BTreeSet::new(), LINUX, never);
    assert_eq!(
        (off.state, off.sign_in.is_none()),
        (SignInCopyState::Off, true)
    );
    let unknown = answer((device, &request("grok")), &both(), LINUX, never);
    assert_eq!(unknown.state, SignInCopyState::Off);
    let mac = Place {
        macos: true,
        system_unit: false,
    };
    let keychain = answer((device, &request("claude_code")), &both(), mac, never);
    assert_eq!(keychain.state, SignInCopyState::Unsupported);

    let missing = answer((device, &request("codex")), &both(), LINUX, |_| {
        Err(SignInCopyState::Missing)
    });
    assert_eq!(
        (missing.state, missing.sign_in.is_none()),
        (SignInCopyState::Missing, true)
    );
    let sent = answer((device, &request("codex")), &both(), LINUX, |program| {
        assert_eq!(program, Program::Codex);
        Ok(daemon_core::wire::SignInBytes::new(zeroize::Zeroizing::new(b"{}".to_vec())).unwrap())
    });
    assert_eq!(sent.state, SignInCopyState::Sent);
    assert!(sent.fits());
    assert_eq!(sent.sign_in.unwrap().decode().unwrap().expose(), b"{}");
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn th206_sign_ins_takes_allow_or_deny_and_one_known_program() {
    assert!(matches!(
        parse(words("sign-ins allow claude_code")),
        Ok(Command::SignIns {
            program: Program::ClaudeCode,
            allow: true
        })
    ));
    assert!(matches!(
        parse(words("sign-ins deny codex")),
        Ok(Command::SignIns {
            program: Program::Codex,
            allow: false
        })
    ));
    for line in [
        "sign-ins",
        "sign-ins allow",
        "sign-ins allow gemini",
        "sign-ins Allow codex",
        "sign-ins allow codex now",
        "sign-ins toggle codex",
    ] {
        assert!(matches!(parse(words(line)), Err(CliError::Usage)), "{line}");
    }
}

#[cfg(unix)]
mod files;
