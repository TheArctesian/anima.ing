#![cfg(target_os = "linux")]
//! The exact calls of the console (`backups.rs` of anima-os-session) against the real program, the
//! real restic, and a real drive that the program mounts itself.
use std::{
    fs,
    io::Write as _,
    os::unix::fs::{PermissionsExt as _, symlink},
    path::Path,
    process::{Command, Stdio},
};

use serde_json::{Value, json};
use uuid::Uuid;

const TOOLS: &str = "/persist/test-tools";
const FOLDERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/console/folders.py");

fn shell(script: &str) -> String {
    let output = Command::new("sh").args(["-euc", script]).output().unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{script}: {error}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// A loop device that `lsblk` shows as a USB drive.
struct Drive {
    device: String,
    file_system: String,
}

impl Drive {
    fn new() -> Self {
        assert!(
            !Path::new("/persist").exists(),
            "this is not a disposable container"
        );
        fs::create_dir_all(TOOLS).unwrap();
        let device = shell(
            "truncate -s 2G /persist/stick; mkfs.ext4 -q /persist/stick; losetup --find --show /persist/stick",
        );
        let file_system = shell("blkid -s UUID -o value /persist/stick");
        fs::create_dir_all("/dev/disk/by-uuid").unwrap();
        symlink(&device, format!("/dev/disk/by-uuid/{file_system}")).unwrap();
        let listed = json!({"blockdevices":[{"type":"disk","tran":"usb","model":"Stick","size":2_147_483_648_u64,
            "fstype":"ext4","label":null,"uuid":file_system,"parttype":null,"mountpoints":[null]}]});
        tool("lsblk", &format!("#!/bin/sh\necho '{listed}'\n"));
        tool("anima-os-folders", &fs::read_to_string(FOLDERS).unwrap());
        start();
        fs::create_dir_all("/run/systemd/timesync").unwrap();
        fs::write("/run/systemd/timesync/synchronized", "").unwrap();
        Self {
            device,
            file_system,
        }
    }
}

impl Drop for Drive {
    fn drop(&mut self) {
        let _ = Command::new("losetup")
            .args(["--detach", &self.device])
            .status();
    }
}

/// The folders that `os/modules/backup.nix` makes at each start.
fn start() {
    for folder in [
        "/persist/anima-backup",
        "/run/anima-backup",
        "/persist/anima-jobs",
        "/run/anima-jobs",
    ] {
        shell(&format!("install -d -m 700 {folder}"));
    }
}

fn tool(name: &str, text: &str) {
    let file = Path::new(TOOLS).join(name);
    fs::write(&file, text).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Starts the program as its package does, with the words of the console.
fn call(words: &str, input: &str) -> (i32, Value) {
    let mut program = Command::new("unshare")
        .args(["--mount", "--propagation", "slave", "--"])
        .arg(env!("CARGO_BIN_EXE_anima-os-backup"))
        .args(words.split(' '))
        .arg("--json")
        .env(
            "PATH",
            format!("{TOOLS}:{}", std::env::var("PATH").unwrap()),
        )
        .env(
            "ANIMA_RESTIC",
            std::env::var_os("ANIMA_TEST_RESTIC").unwrap(),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // The program can end without reading it.
    let _ = program.stdin.take().unwrap().write_all(input.as_bytes());
    let output = program.wait_with_output().unwrap();
    let answer = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        !fs::read_to_string("/proc/self/mountinfo")
            .unwrap()
            .contains("anima-backup")
    );
    (output.status.code().unwrap(), answer)
}

fn done(words: &str, input: &str) -> Value {
    let (status, mut answer) = call(words, input);
    assert_eq!(
        (status, &answer["ok"]),
        (0, &json!(true)),
        "{words}: {answer}"
    );
    answer["data"].take()
}

/// Long work: the console adds the job, and asks a second time in vain.
fn work(words: &str) -> Value {
    let words = format!("{words} --job {}", Uuid::now_v7());
    let first = done(&words, "");
    assert_eq!(done(&words, "")["alreadyStarted"], true, "{words}");
    first
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

/// What the first server made: a place with a checked key, and a shared folder.
struct Server {
    place: String,
    key: String,
    thing: String,
    live: String,
}

impl Server {
    fn new(drive: &Drive) -> Self {
        let made = shell(&format!(
            "{TOOLS}/anima-os-folders create --name Photos --limit 1073741824"
        ));
        let made: Value = serde_json::from_str(&made).unwrap();
        let live = text(&made["data"]["path"]).to_owned();
        shell(&format!(
            "mkdir {live}/2026; echo sand > '{live}/2026/beach day.jpg'; chmod 2770 {live}/2026"
        ));
        assert_eq!(done("status", "")["state"], "not_set_up");
        assert_eq!(done("plan", "")["things"].as_array().unwrap().len(), 2);
        let candidate = done("place list", "")["candidates"][0].take();
        assert_eq!(candidate["fileSystem"], json!(drive.file_system));
        assert!(candidate["freeBytes"].as_u64().is_some());

        let asked = json!({"fileSystem":drive.file_system,"name":"Blue drive"}).to_string();
        let added = done("place add --input-fd 0", &asked);
        let place = text(&added["place"]["id"]).to_owned();
        let key = done(&format!("recovery create {place}"), "");
        let key = text(&key["recoveryKey"]).to_owned();
        assert_eq!(call(&format!("run --all --place {place}"), "").0, 9);
        done(
            &format!("recovery check {place} --key-fd 0"),
            &format!("{key}\n"),
        );
        Self {
            place,
            key,
            thing: format!("folder:{}", text(&made["data"]["id"])),
            live,
        }
    }

    /// The copy of the shared folder.
    fn copies(&self) -> String {
        let Self { place, thing, .. } = self;
        let runs = work(&format!("run --all --place {place}"));
        assert_eq!(runs["runs"].as_array().unwrap().len(), 2);
        let runs = work(&format!("run {thing} --place {place}"));
        let copy = text(&runs["runs"][0]["copy"]).to_owned();
        assert_eq!(done("copies", "")["copies"].as_array().unwrap().len(), 3);
        let of_thing = done(&format!("copies {thing}"), "");
        assert_eq!(of_thing["copies"].as_array().unwrap().len(), 2);
        let newest = done("copies --newest", "");
        assert_eq!(newest["copies"].as_array().unwrap().len(), 2);
        let newest = done(&format!("copies {thing} --newest"), "");
        assert_eq!(newest["copies"][0]["copy"], copy);
        assert_eq!(newest["copies"][0]["name"], of_thing["copies"][0]["name"]);
        done(&format!("plan {thing}"), "");
        let files = done(&format!("files {copy} /2026 --first 0"), "");
        assert_eq!(files["entries"][0]["path"], "/2026/beach day.jpg");
        copy
    }

    fn restores(&self, copy: &str) {
        let Self {
            place, thing, live, ..
        } = self;
        let back = work(&format!("restore {copy} {thing} --path /2026"));
        shell(&format!(
            "grep sand '{}/2026/beach day.jpg'",
            text(&back["path"])
        ));
        let back = work(&format!("restore {copy} {thing}"));
        let back = text(&back["path"]);
        let mode = shell(&format!("diff -r {back} {live} && stat -c %a {back}/2026"));
        assert_eq!(mode, "2770");
        work(&format!("test --place {place}"));
        work(&format!("cleanup --place {place} --agree"));
        assert_eq!(call(&format!("cancel {}", Uuid::now_v7()), "").0, 2);
        // The restored folders have no copy yet.
        assert_eq!(done("status", "")["state"], "waiting");
    }

    fn key_is_nowhere(&self) {
        shell(&format!("! grep -rqF -- {} /persist /run", self.key));
    }

    /// The drive goes to a new server, which has nothing else.
    fn lost(&self, drive: &Drive) {
        done(&format!("place forget {}", self.place), "");
        shell(
            "rm -r /persist/anima-backup /persist/folders /persist/anima-jobs /run/anima-backup /run/anima-jobs",
        );
        start();
        let asked = json!({"fileSystem":drive.file_system,"name":"Old","recoveryKey":self.key});
        let adopted = done("adopt --input-fd 0", &asked.to_string());
        let old = text(&adopted["place"]["id"]).to_owned();
        let mut found = adopted["things"].as_array().unwrap().iter();
        let photos = found
            .find(|found| found["thing"] == json!(self.thing))
            .unwrap();
        assert_eq!(photos["name"], "Photos");
        let back = work(&format!("restore {} {}", text(&photos["copy"]), self.thing));
        shell(&format!(
            "grep sand '{}/2026/beach day.jpg'",
            text(&back["path"])
        ));
        assert_eq!(call(&format!("run server --place {old}"), "").0, 9);
        done(&format!("place take-over {old} --old-server-off"), "");

        let runs = work(&format!("run server --place {old}"));
        let copy = text(&runs["runs"][0]["copy"]).to_owned();
        let back = work(&format!("restore {copy} server"));
        assert_eq!(back["folder"], Value::Null);
        let files = format!("/persist/anima-backup/restores/{}", text(&back["job"]));
        assert_eq!(text(&back["path"]), files);
        shell(&format!("test -s {files}/settings.json"));
    }
}

#[test]
#[ignore = "requires root, loop devices and an unused /persist in a disposable Linux container"]
fn each_call_of_the_console_works_with_a_real_drive() {
    let drive = Drive::new();
    let server = Server::new(&drive);
    let copy = server.copies();
    server.restores(&copy);
    server.key_is_nowhere();
    server.lost(&drive);
    server.key_is_nowhere();
}
