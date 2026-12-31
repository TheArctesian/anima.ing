mod key;
mod people;

use super::*;
use std::{fs, path::PathBuf};
use tempfile::TempDir;

const PLACE: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";
const OPTIONS: [&str; 10] = [
    "--expand-environment=no",
    "--description=Backup work",
    "--property=StandardOutput=null",
    "--property=RuntimeMaxSec=infinity",
    "--property=TimeoutStopSec=2min",
    "--property=LimitCORE=0",
    "--property=CPUWeight=20",
    "--property=MemoryHigh=1G",
    "--property=OOMScoreAdjust=500",
    "--property=TasksMax=128",
];

/// Programs of the test in place of the installed ones. Each writes down its arguments.
struct Machine {
    folder: TempDir,
}

impl Machine {
    fn new(backup: &str) -> Self {
        let machine = Self {
            folder: tempfile::tempdir().expect("folder"),
        };
        machine.script("backup", backup);
        machine.script("systemd-run", "sleep 9");
        machine.script("systemctl", "echo active");
        machine
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    fn script(&self, name: &str, body: &str) {
        let log = self.path(&format!("{name}.args"));
        let text = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >{}\n{body}\n",
            log.display()
        );
        // Another process writes the file: while a test beside this one starts a program, that
        // program holds each file that is open for writing here, and Linux then refuses to run it.
        let path = self.path(name);
        let write = "printf '%s' \"$2\" >\"$1\" && chmod 755 \"$1\"";
        let written = std::process::Command::new("/bin/sh")
            .args(["-c", write, "sh"])
            .arg(path)
            .arg(text)
            .status();
        assert!(written.expect("shell").success());
    }

    fn words(&self, name: &str) -> String {
        let text = fs::read_to_string(self.path(&format!("{name}.args"))).unwrap_or_default();
        text.lines().collect::<Vec<_>>().join(" ")
    }

    async fn ask(&self, operation: &str, args: Value) -> Result<Value> {
        let path = |name| self.path(name).to_str().expect("path").to_owned();
        let (backup, systemd_run, systemctl) =
            (path("backup"), path("systemd-run"), path("systemctl"));
        let program = Program {
            backup: &backup,
            systemd_run: &systemd_run,
            systemctl: &systemctl,
        };
        dispatch(&program, operation, args).await
    }
}

fn says(reply: &Value) -> String {
    format!("cat >/dev/null; echo '{reply}'")
}

fn done(data: &Value) -> String {
    says(&json!({"version":1,"ok":true,"data":data}))
}

fn copy() -> String {
    "ab".repeat(32)
}

#[tokio::test]
async fn each_short_operation_is_one_fixed_call() {
    let place = json!({"place":PLACE});
    let agreed = json!({"place":PLACE,"confirmed":true});
    let drive = json!({"fileSystem":"8A1B-22C4","name":"Blue drive"});
    let files = format!("files {} /2026 --first 1000 --json", copy());
    let forget = format!("place forget {PLACE} --json");
    let take_over = format!("place take-over {PLACE} --old-server-off --json");
    let create = format!("recovery create {PLACE} --json");
    let cancel = format!("cancel {PLACE} --json");
    let rows = [
        ("backup-status", json!({}), "status --json"),
        ("backup-places", json!({}), "place list --json"),
        (
            "backup-plan",
            json!({"thing":"server"}),
            "plan server --json",
        ),
        ("backup-copies", json!({}), "copies --json"),
        (
            "backup-copies",
            json!({"thing":"server","newest":true}),
            "copies server --newest --json",
        ),
        ("backup-copies", json!({"newest":false}), "copies --json"),
        (
            "backup-files",
            json!({"copy":copy(),"path":"/2026","first":1000}),
            &files,
        ),
        ("backup-place-add", drive, "place add --input-fd 0 --json"),
        ("backup-place-forget", agreed.clone(), &forget),
        ("backup-take-over", agreed, &take_over),
        ("backup-key-create", place, &create),
        ("backup-cancel", json!({"job":PLACE}), &cancel),
    ];
    for (operation, args, words) in rows {
        let machine = Machine::new(&done(&json!({"copies":[],"entries":[]})));
        machine.ask(operation, args).await.expect(operation);
        assert_eq!(machine.words("backup"), words, "{operation}");
    }
}

#[tokio::test]
async fn long_work_answers_with_its_job_while_it_still_runs() {
    let agreed = json!({"place":PLACE,"confirmed":true});
    let restore = json!({"copy":copy(),"thing":"folder:a","path":"/private $HOME ${X} $$ name"});
    let rows = [
        (
            "backup-run",
            json!({"thing":"server","place":PLACE}),
            format!("run server --place {PLACE}"),
        ),
        (
            "backup-run-all",
            json!({"place":PLACE}),
            format!("run --all --place {PLACE}"),
        ),
        (
            "backup-restore",
            restore,
            format!(
                "restore {} folder:a --path /private $HOME ${{X}} $$ name",
                copy()
            ),
        ),
        (
            "backup-test",
            json!({"place":PLACE}),
            format!("test --place {PLACE}"),
        ),
        (
            "backup-cleanup-agree",
            agreed,
            format!("cleanup --place {PLACE} --agree"),
        ),
    ];
    for (operation, args, words) in rows {
        let machine = Machine::new("exit 1");
        let started = std::time::Instant::now();
        let answer = machine.ask(operation, args).await.expect(operation);
        assert!(
            started.elapsed().as_secs() < 8,
            "{operation} held the session"
        );
        let job = answer["job"].as_str().expect("job");
        let unit = machine.words("systemd-run");
        let end = format!("/backup {words} --job {job} --json");
        assert!(unit.ends_with(&end), "{unit}");
        let options = unit.split(" -- ").next().expect("options");
        assert!(options.contains(&format!("--unit anima-backup-job-{job}.service")));
        for option in OPTIONS {
            assert!(options.contains(option), "{option}");
        }
        assert!(!options.contains("private"));
    }
}

#[tokio::test]
async fn work_that_did_not_start_is_not_a_job() {
    let run = || json!({"thing":"server","place":PLACE});
    let machine = Machine::new("exit 1");
    for (status, text) in [
        (4, "The backup drive is not connected."),
        (
            11,
            "The clock of the server is not set. Connect the server to the internet, so that it reaches a time server.",
        ),
        (99, "The backup program could not finish. Try again."),
    ] {
        machine.script("systemd-run", &format!("exit {status}"));
        let error = machine.ask("backup-run", run()).await.expect_err("refused");
        assert_eq!(error.to_string(), text);
    }
    let machine = Machine::new("exit 1");
    machine.script("systemctl", "echo inactive");
    assert!(machine.ask("backup-run", run()).await.is_err());
}

#[tokio::test(start_paused = true)]
async fn a_call_that_opens_the_drives_gets_the_time_for_it() {
    let machine = Machine::new("exec sleep 5");
    for (operation, args, seconds) in [
        ("backup-status", json!({}), 30),
        ("backup-places", json!({}), 120),
        ("backup-plan", json!({}), 120),
        ("backup-copies", json!({"newest":true}), 120),
        ("backup-files", json!({"copy":copy(),"path":"/"}), 120),
    ] {
        // The clock of the test jumps to the end of the limit while the program still sleeps.
        let start = tokio::time::Instant::now();
        assert!(machine.ask(operation, args).await.is_err());
        assert_eq!(start.elapsed().as_secs(), seconds, "{operation}");
    }
}

#[tokio::test]
async fn a_request_that_is_not_exact_reaches_no_program() {
    let long = "a".repeat(5_000);
    let refused = [
        ("backup-status", json!({"x":1})),
        ("backup-plan", json!({"thing":"--host"})),
        ("backup-plan", json!({"thing":"app:../x"})),
        (
            "backup-copies",
            json!({"thing":format!("app:{}", "a".repeat(65))}),
        ),
        ("backup-files", json!({"copy":"latest","path":"/"})),
        ("backup-files", json!({"copy":"abcdef12","path":"/"})),
        ("backup-files", json!({"copy":copy(),"path":"--help"})),
        ("backup-files", json!({"copy":copy(),"path":"/a/../b"})),
        ("backup-files", json!({"copy":copy(),"path":"/a\0b"})),
        (
            "backup-files",
            json!({"copy":copy(),"path":format!("/{long}")}),
        ),
        ("backup-files", json!({"copy":copy(),"path":"/","first":-1})),
        (
            "backup-place-add",
            json!({"fileSystem":"../sda","name":"a"}),
        ),
        (
            "backup-place-add",
            json!({"fileSystem":"8A1B","name":"a\u{202e}b"}),
        ),
        ("backup-place-add", json!({"fileSystem":"8A1B","name":" "})),
        ("backup-place-forget", json!({"place":PLACE})),
        ("backup-take-over", json!({"place":PLACE,"confirmed":false})),
        ("backup-cleanup-agree", json!({"place":PLACE})),
        ("backup-key-create", json!({"place":"--all"})),
        (
            "backup-key-check",
            json!({"place":PLACE,"recoveryKey":"a\nb"}),
        ),
        (
            "backup-key-check",
            json!({"place":PLACE,"recoveryKey":long}),
        ),
        ("backup-run", json!({"thing":"server"})),
        ("backup-run-all", json!({})),
        ("backup-run-all", json!({"place":PLACE,"thing":"server"})),
        (
            "backup-restore",
            json!({"copy":copy(),"thing":"server","path":"etc"}),
        ),
        ("backup-cancel", json!({"job":"1"})),
        ("backup-erase", json!({})),
    ];
    let machine = Machine::new(&done(&json!({})));
    for (operation, args) in refused {
        let asked = machine.ask(operation, args.clone()).await;
        let text = asked.expect_err(operation).to_string();
        let own = ["Invalid backup request.", "Unsupported backup operation."];
        assert!(own.contains(&&*text), "{operation} {args}: {text}");
    }
    assert_eq!(machine.words("backup") + &machine.words("systemd-run"), "");
}

#[tokio::test]
async fn an_answer_is_bounded_and_one_of_another_form_is_refused() {
    let many = |count: usize, member: &str| {
        let row = json!({"copy":copy()});
        json!({ member: vec![row; count] })
    };
    let ask = async |data: &Value, operation: &str, args: Value| {
        Machine::new(&done(data)).ask(operation, args).await
    };
    let copies = ask(&many(1_003, "copies"), "backup-copies", json!({})).await;
    let copies = copies.expect("copies");
    assert_eq!(copies["copies"].as_array().map(Vec::len), Some(MOST_COPIES));
    assert_eq!(copies["more"], 3);
    let top = json!({"copy":copy(),"path":"/"});
    let files = ask(&many(1_001, "entries"), "backup-files", top).await;
    assert!(files.is_err());
    for reply in [
        json!({"version":2,"ok":true,"data":{}}),
        json!({"version":1,"ok":"true","data":{}}),
        json!({"version":1,"ok":true}),
    ] {
        let machine = Machine::new(&says(&reply));
        assert!(machine.ask("backup-status", json!({})).await.is_err());
    }
}

#[tokio::test]
async fn a_program_that_is_not_there_is_named_as_such() {
    let machine = Machine::new("");
    fs::remove_file(machine.path("backup")).expect("remove");
    let error = machine.ask("backup-status", json!({})).await;
    let text = error.expect_err("absent").to_string();
    assert_eq!(text, "This version of Anima OS does not make backups.");
}
