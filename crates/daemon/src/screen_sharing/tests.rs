//! The setup against a temporary home: a fake `systemctl`, `dpkg-query` and `krfb`, a local
//! listener in place of krfb's port, and a fake hub. Nothing here reaches the real `krfbrc` or
//! the real `krfb.service`.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Json, Router, routing::post};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{DaemonToken, PushAccepted, ScreenSharingAsk, VncPassword, VncReport};
use reqwest::Url;
use static_assertions::assert_not_impl_any;
use uuid::Uuid;

use super::ScreenSharing;
use super::krfb::{Host, Tools, release, unit_text};
use super::krfbrc::{self, BACKUP, stored_password, with_password};
use super::password::ALPHABET;
use crate::config::home::Home;
use crate::hub::{HubClient, TIMEOUT};
use crate::keys::keeper::Asking;

assert_not_impl_any!(VncPassword: std::fmt::Debug, std::fmt::Display, Clone);
assert_not_impl_any!(VncReport: std::fmt::Debug, Clone);

#[test]
fn lvs_the_daemon_reads_the_request_of_accepted_and_ignores_unknown_members() {
    let text = r#"{"screenSharing":{"setUp":"00000000-0000-0000-0000-00000000002a","later":1},"other":{}}"#;
    let accepted: PushAccepted = serde_json::from_str(text).unwrap();
    assert_eq!(accepted.screen_sharing, Some(ask(Uuid::from_u128(42))));
    let none: PushAccepted = serde_json::from_str("{}").unwrap();
    assert_eq!(none.screen_sharing, None);
}

const OTHER_KEYS: &str = "[MainWindow]\nstartMinimized=true\n\n[Security]\nallowDesktopControl=true\ndesktopPassword=old\nnoWallet=false\n\n[TCP]\nport=5900\n";

#[test]
fn lvs_004_the_edit_keeps_each_other_key_and_sets_the_owned_ones_once() {
    let text = with_password(OTHER_KEYS, "abcd2345");
    assert_eq!(
        *text,
        format!(
            "[MainWindow]\nstartMinimized=true\n\n[Security]\nallowDesktopControl=true\ndesktopPassword={o}\nnoWallet=true\nallowUnattendedAccess=true\nunattendedPassword={o}\n\n[TCP]\nport=5900\n",
            o = *super::obscure::obscure("abcd2345")
        )
    );
    assert_eq!(
        stored_password(&text).as_deref().map(String::as_str),
        Some("abcd2345")
    );
    let again = with_password(&text, "efgh6789");
    assert_eq!(again.matches("desktopPassword=").count(), 1);
    assert_eq!(
        stored_password(&again).as_deref().map(String::as_str),
        Some("efgh6789")
    );
}

#[test]
fn lvs_004_a_file_with_no_security_group_gets_one() {
    for start in ["", "[TCP]\nport=5900\n"] {
        let text = with_password(start, "abcd2345");
        assert!(text.starts_with(start), "{text:?}");
        assert!(text.contains("[Security]\nnoWallet=true\nallowUnattendedAccess=true\n"));
        assert_eq!(
            stored_password(&text).as_deref().map(String::as_str),
            Some("abcd2345")
        );
    }
}

/// The plan's acceptance (LVS-T3): KDE's own reader gives back the obscured password. Runs only
/// where `kreadconfig5` is installed; its value is then put through KDE's obscure, as krfb does.
#[test]
fn lvs_004_kdes_reader_reads_the_written_password_back() {
    let Some(reader) = ["/usr/bin/kreadconfig5", "/usr/bin/kreadconfig6"]
        .into_iter()
        .map(Path::new)
        .find(|path| path.is_file())
    else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("krfbrc");
    std::fs::write(&path, OTHER_KEYS).unwrap();
    krfbrc::replace(&path, &with_password(OTHER_KEYS, "Qx7Tz9kP")).unwrap();
    let read = |key: &str, group: &str| {
        let output = std::process::Command::new(reader)
            .env("XDG_CONFIG_HOME", dir.path())
            .args([
                "--file",
                path.to_str().unwrap(),
                "--group",
                group,
                "--key",
                key,
            ])
            .output()
            .unwrap();
        String::from_utf8(output.stdout)
            .unwrap()
            .trim_end_matches('\n')
            .to_owned()
    };
    assert_eq!(
        *super::obscure::obscure(&read("desktopPassword", "Security")),
        "Qx7Tz9kP"
    );
    assert_eq!(
        *super::obscure::obscure(&read("unattendedPassword", "Security")),
        "Qx7Tz9kP"
    );
    assert_eq!(read("noWallet", "Security"), "true");
    assert_eq!(read("port", "TCP"), "5900");
    assert_eq!(
        std::fs::read_to_string(dir.path().join(BACKUP)).unwrap(),
        OTHER_KEYS
    );
}

#[test]
fn lvs_d1_the_release_reads_from_a_package_version() {
    assert_eq!(release("4:23.08.5-0ubuntu3"), Some((23, 8)));
    assert_eq!(release("24.02.1"), Some((24, 2)));
    assert_eq!(release("unknown"), None);
}

#[test]
fn lvs_d1_the_unit_names_the_patched_plugin_only_when_given() {
    let with = unit_text(
        Path::new("/usr/bin/krfb"),
        Some(Path::new("/home/u/.local/lib/krfb-qtplugins")),
    );
    assert!(with.contains("Environment=QT_PLUGIN_PATH=/home/u/.local/lib/krfb-qtplugins\n"));
    assert!(with.contains("ExecStart=/usr/bin/krfb --nodialog\n"));
    assert!(!unit_text(Path::new("/usr/bin/krfb"), None).contains("QT_PLUGIN_PATH"));
}

/// A temporary computer: `bin/` holds the fakes, `config/` is the user's configuration folder,
/// and `systemctl.log` lists each call of the fake `systemctl`.
struct Computer {
    dir: tempfile::TempDir,
    listener: std::net::TcpListener,
}

impl Computer {
    fn new(with_krfb: bool, systemctl_status: u8) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let log = dir.path().join("systemctl.log");
        script(
            &bin.join("systemctl"),
            &format!(
                "echo \"$@\" >> '{}'\nexit {systemctl_status}",
                log.display()
            ),
        );
        script(&bin.join("dpkg-query"), "printf '4:23.08.5-0ubuntu3'");
        if with_krfb {
            script(&bin.join("krfb"), "exit 0");
        }
        let plugin = dir.path().join("plugins/krfb/framebuffer");
        std::fs::create_dir_all(&plugin).unwrap();
        std::fs::write(plugin.join("pw.so"), b"").unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        Self { dir, listener }
    }

    fn host(&self) -> Host {
        let bin = self.dir.path().join("bin");
        Host {
            config: self.dir.path().join("config"),
            plugins: self.dir.path().join("plugins"),
            path: bin.clone().into_os_string(),
            tools: Tools {
                systemctl: bin.join("systemctl"),
                dpkg_query: bin.join("dpkg-query"),
            },
            listen: self.listener.local_addr().unwrap(),
        }
    }

    fn calls(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("systemctl.log")).unwrap_or_default()
    }

    fn home(&self) -> Home {
        Home::at(self.dir.path().join("daemon"))
    }
}

fn script(path: &PathBuf, body: &str) {
    std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A hub that keeps each report body and answers with `status`.
#[derive(Clone)]
struct FakeHub {
    bodies: Arc<Mutex<Vec<serde_json::Value>>>,
    stale_first: Arc<Mutex<bool>>,
}

impl FakeHub {
    async fn start(stale_first: bool) -> (Self, HubClient) {
        let hub = Self {
            bodies: Arc::default(),
            stale_first: Arc::new(Mutex::new(stale_first)),
        };
        let kept = hub.clone();
        let app = Router::new().route(
            "/daemon/v1/screen-sharing/vnc",
            post(move |Json(body): Json<serde_json::Value>| {
                let kept = kept.clone();
                async move {
                    kept.bodies.lock().unwrap().push(body);
                    let mut stale = kept.stale_first.lock().unwrap();
                    if std::mem::take(&mut *stale) {
                        return (
                            StatusCode::CONFLICT,
                            Json(serde_json::json!({ "error": "STALE" })),
                        )
                            .into_response();
                    }
                    StatusCode::NO_CONTENT.into_response()
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client =
            HubClient::new(Url::parse(&format!("http://{address}/")).unwrap(), TIMEOUT).unwrap();
        (hub, client)
    }

    fn bodies(&self) -> Vec<serde_json::Value> {
        self.bodies.lock().unwrap().clone()
    }
}

fn device() -> Uuid {
    Uuid::from_u128(7)
}

fn ask(request: Uuid) -> ScreenSharingAsk {
    ScreenSharingAsk { set_up: request }
}

fn now() -> DateTime<Utc> {
    DateTime::UNIX_EPOCH
}

#[tokio::test]
async fn lvs_002_to_005_a_request_sets_krfb_up_once_and_tells_the_hub_the_password() {
    let computer = Computer::new(true, 0);
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));
    let request = Uuid::from_u128(42);

    sharing.follow(&asking, Some(ask(request)), now()).await;
    sharing.follow(&asking, Some(ask(request)), now()).await;

    let bodies = hub.bodies();
    assert_eq!(
        bodies.len(),
        1,
        "one setup and one report for one request: {bodies:?}"
    );
    let body = &bodies[0];
    assert_eq!(body["device"], device().to_string());
    assert_eq!(body["request"], request.to_string());
    assert_eq!(body["outcome"], "set");
    let password = body["password"].as_str().unwrap();
    assert_eq!(password.len(), 8);
    assert!(password.bytes().all(|byte| ALPHABET.contains(&byte)));

    let host = computer.host();
    let written = krfbrc::read(&host.krfbrc()).unwrap();
    assert_eq!(
        stored_password(&written).as_deref().map(String::as_str),
        Some(password)
    );
    let unit = std::fs::read_to_string(host.unit_file()).unwrap();
    assert!(
        unit.contains("QT_PLUGIN_PATH"),
        "krfb 23.08 gets the patched plugin: {unit}"
    );
    assert_eq!(
        computer.calls(),
        "--user daemon-reload\n--user enable krfb.service\n--user restart krfb.service\n"
    );
    assert!(
        !sharing.drifted(),
        "krfb holds the password the daemon wrote"
    );
}

#[tokio::test]
async fn lvs_004_an_existing_unit_is_stopped_before_krfbrc_changes_and_kept() {
    let computer = Computer::new(true, 0);
    let host = computer.host();
    std::fs::create_dir_all(host.unit_file().parent().unwrap()).unwrap();
    std::fs::write(host.unit_file(), "[Service]\nExecStart=/usr/bin/krfb\n").unwrap();
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(host.clone()));

    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;

    assert_eq!(hub.bodies()[0]["outcome"], "set");
    assert_eq!(
        computer.calls(),
        "--user stop krfb.service\n--user restart krfb.service\n"
    );
    assert_eq!(
        std::fs::read_to_string(host.unit_file()).unwrap(),
        "[Service]\nExecStart=/usr/bin/krfb\n"
    );
}

#[tokio::test]
async fn lvs_002_a_computer_with_no_krfb_reports_no_server_with_no_password() {
    let computer = Computer::new(false, 0);
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));

    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;

    let bodies = hub.bodies();
    assert_eq!(
        bodies,
        [
            serde_json::json!({ "device": device(), "request": Uuid::from_u128(1), "outcome": "no_server" })
        ]
    );
    assert_eq!(computer.calls(), "");
}

#[tokio::test]
async fn lvs_005_a_failed_restart_reports_failed_with_no_password() {
    let computer = Computer::new(true, 1);
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));

    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;

    let bodies = hub.bodies();
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0]["outcome"], "failed");
    assert!(bodies[0].get("password").is_none(), "{:?}", bodies[0]);
}

#[tokio::test]
async fn lvs_006_a_set_for_a_request_that_is_not_open_goes_again_as_the_replacement() {
    let computer = Computer::new(true, 0);
    let (hub, client) = FakeHub::start(true).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));

    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;

    let bodies = hub.bodies();
    assert_eq!(bodies.len(), 2, "{bodies:?}");
    assert_eq!(bodies[1]["request"], serde_json::Value::Null);
    assert_eq!(bodies[0]["password"], bodies[1]["password"]);
}

#[tokio::test]
async fn lvs_006_a_changed_krfb_password_is_replaced_with_no_request() {
    let computer = Computer::new(true, 0);
    let (hub, client) = FakeHub::start(false).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let host = computer.host();
    let mut sharing = ScreenSharing::open(&computer.home(), Some(host.clone()));
    sharing
        .follow(&asking, Some(ask(Uuid::from_u128(1))), now())
        .await;
    sharing.follow(&asking, None, now()).await;
    assert_eq!(hub.bodies().len(), 1, "no drift, no report");

    let text = krfbrc::read(&host.krfbrc()).unwrap();
    krfbrc::replace(&host.krfbrc(), &with_password(&text, "Zzzz2222")).unwrap();
    assert!(sharing.drifted());
    sharing
        .follow(&asking, None, now() + TimeDelta::minutes(1))
        .await;
    assert_eq!(
        hub.bodies().len(),
        1,
        "the check waits 10 minutes after the last one"
    );
    sharing
        .follow(&asking, None, now() + TimeDelta::minutes(11))
        .await;

    let bodies = hub.bodies();
    assert_eq!(bodies.len(), 2, "{bodies:?}");
    assert_eq!(bodies[1]["request"], serde_json::Value::Null);
    assert_eq!(bodies[1]["outcome"], "set");
    assert!(!sharing.drifted());
}

#[tokio::test]
async fn lvs_006_a_daemon_that_never_set_a_password_sees_no_drift() {
    let computer = Computer::new(true, 0);
    let sharing = ScreenSharing::open(&computer.home(), Some(computer.host()));
    assert!(!sharing.drifted());
}
