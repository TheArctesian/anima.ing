//! K8 Section 15: the hold follows the mode and the power source, and ends with the daemon.

use std::{fs, os::unix::fs::PermissionsExt as _, path::PathBuf, process::Command, time::Duration};

use daemon_core::{
    hardware::power::Power,
    wire::{KeepAwakeMode, KeepAwakeState},
};
use tempfile::TempDir;

use super::{Exchange, hold::Programs, keeper::Keeper};

const BATTERY: Option<Power> = Some(Power::Battery { percent: 80 });
const MAINS: Option<Power> = Some(Power::Mains);

struct StandIn {
    dir: TempDir,
}

impl StandIn {
    /// A program that writes each start with its arguments to a file, then runs `body`.
    fn new(body: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let stand_in = Self { dir };
        let log = stand_in.log();
        let script = format!("#!/bin/sh\necho \"$*\" >> '{}'\n{body}\n", log.display());
        fs::write(stand_in.program(), script).unwrap();
        fs::set_permissions(stand_in.program(), fs::Permissions::from_mode(0o755)).unwrap();
        stand_in
    }

    fn program(&self) -> PathBuf {
        self.dir.path().join("program")
    }

    fn log(&self) -> PathBuf {
        self.dir.path().join("starts")
    }

    fn starts(&self) -> Vec<String> {
        fs::read_to_string(self.log())
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// A busy computer can take longer to run the stand-in than the keeper waits for it.
    async fn started(&self) -> Vec<String> {
        for _ in 0..200 {
            if !self.starts().is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        self.starts()
    }

    fn mac(&self) -> Keeper {
        Keeper::new(Programs::Mac {
            caffeinate: self.program(),
        })
    }

    fn linux(&self) -> Keeper {
        Keeper::new(Programs::Linux {
            inhibit: self.program(),
        })
    }
}

fn runs(process: u32) -> bool {
    Command::new("/bin/kill")
        .args(["-0", &process.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

async fn ends(process: u32) {
    for _ in 0..200 {
        if !runs(process) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the hold program {process} still runs");
}

#[tokio::test]
async fn on_mains_holds_on_mains_only_and_says_why_it_does_not() {
    let program = StandIn::new("exec sleep 60");
    let mut keeper = program.mac();
    for (mode, power, state) in [
        (KeepAwakeMode::Never, MAINS, KeepAwakeState::Off),
        (KeepAwakeMode::OnMains, BATTERY, KeepAwakeState::OnBattery),
        (KeepAwakeMode::OnMains, None, KeepAwakeState::PowerUnknown),
    ] {
        assert_eq!(keeper.follow(mode, power).await, state);
        assert!(keeper.process().is_none(), "{mode:?} {power:?}");
    }
    assert_eq!(program.starts(), [] as [String; 0]);

    let held = keeper.follow(KeepAwakeMode::OnMains, MAINS).await;
    assert_eq!(held, KeepAwakeState::Held);
    let process = keeper.process().unwrap();
    assert_eq!(
        keeper.follow(KeepAwakeMode::Always, None).await,
        KeepAwakeState::Held
    );
    assert_eq!(keeper.process(), Some(process), "one hold for both modes");
    assert_eq!(
        program.started().await,
        [format!("-i -w {}", std::process::id())],
        "it follows the daemon and holds idle sleep only"
    );

    keeper.follow(KeepAwakeMode::OnMains, BATTERY).await;
    ends(process).await;
}

#[tokio::test]
async fn a_hold_whose_program_ended_starts_again() {
    let program = StandIn::new("exec sleep 60");
    let mut keeper = program.mac();
    keeper.follow(KeepAwakeMode::Always, None).await;
    let first = keeper.process().unwrap();
    Command::new("/bin/kill")
        .args(["-9", &first.to_string()])
        .status()
        .unwrap();
    for _ in 0..200 {
        let state = keeper.follow(KeepAwakeMode::Always, None).await;
        assert_eq!(state, KeepAwakeState::Held);
        if program.starts().len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_ne!(keeper.process(), Some(first));
}

#[tokio::test]
async fn a_refused_or_missing_program_is_unavailable() {
    let refused = StandIn::new("exit 1");
    let missing = PathBuf::from("/nonexistent/program");
    let mut slow = refused.mac();
    let mut state = KeepAwakeState::Held;
    for _ in 0..20 {
        // A refusal after the wait of `caffeinate` is seen at the next check.
        state = slow.follow(KeepAwakeMode::Always, None).await;
        if state != KeepAwakeState::Held {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(state, KeepAwakeState::Unavailable);
    let mut keepers = [
        refused.linux(),
        Keeper::new(Programs::Mac {
            caffeinate: missing.clone(),
        }),
        Keeper::new(Programs::Linux { inhibit: missing }),
    ];
    for keeper in &mut keepers {
        let state = keeper.follow(KeepAwakeMode::Always, None).await;
        assert_eq!(state, KeepAwakeState::Unavailable);
    }
}

/// The stand-in of `systemd-inhibit` runs the command after its options, as the real one does.
const RUN_COMMAND: &str = r#"while [ "${1#--}" != "$1" ]; do shift; done; [ "$(uname)" = Linux ] || { echo held; exec sleep 60; }; "$@""#;

#[tokio::test]
async fn linux_holds_sleep_and_falls_back_to_idle_when_logind_refuses_it() {
    let allowed = StandIn::new(RUN_COMMAND);
    let mut keeper = allowed.linux();
    let state = keeper.follow(KeepAwakeMode::Always, None).await;
    assert_eq!(state, KeepAwakeState::Held);
    assert!(allowed.starts()[0].starts_with("--what=sleep:idle "));
    assert!(allowed.starts()[0].contains("--mode=block"));
    let process = keeper.process().unwrap();
    drop(keeper);
    ends(process).await;

    let idle_only = StandIn::new(&format!(
        "case \"$1\" in *sleep*) exit 1;; esac\n{RUN_COMMAND}"
    ));
    let state = idle_only.linux().follow(KeepAwakeMode::Always, None).await;
    assert_eq!(state, KeepAwakeState::HeldIdle);
    assert_eq!(idle_only.starts().len(), 2);
}

#[test]
fn an_answer_with_no_mode_keeps_the_last_one() {
    let exchange = Exchange::default();
    assert!(exchange.member().is_none(), "no state, no member");
    let mut asked = exchange.asked.subscribe();
    exchange.ask(Some(KeepAwakeMode::Always));
    exchange.ask(None);
    assert_eq!(*asked.borrow_and_update(), Some(KeepAwakeMode::Always));
    exchange.ask(Some(KeepAwakeMode::Always));
    assert!(!asked.has_changed().unwrap(), "the same mode again");
    exchange.report(KeepAwakeState::Held);
    assert_eq!(exchange.member().unwrap().state, KeepAwakeState::Held);
}

/// The real program of macOS, whose assertion `pmset` lists.
#[cfg(target_os = "macos")]
#[tokio::test]
async fn macos_lists_the_hold_while_it_is_held_and_not_after() {
    let listed = |process: u32| {
        let report = Command::new("/usr/bin/pmset")
            .args(["-g", "assertions"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&report.stdout).lines().any(|line| {
            line.contains(&format!("pid {process}(caffeinate)"))
                && line.contains("PreventUserIdleSystemSleep")
        })
    };
    let mut keeper = Keeper::new(Programs::of_this_system());
    let state = keeper.follow(KeepAwakeMode::Always, None).await;
    assert_eq!(state, KeepAwakeState::Held);
    let process = keeper.process().unwrap();
    assert!(listed(process));
    keeper.follow(KeepAwakeMode::Never, None).await;
    ends(process).await;
    assert!(!listed(process));
}
