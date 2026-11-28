//! The setup against a temporary home: a fake `systemctl`, `dpkg-query` and `krfb`, a local
//! listener in place of krfb's port, and a fake hub. Nothing here reaches the real `krfbrc` or
//! the real `krfb.service`.

mod krfbrc;
mod setup;

use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Json, Router, routing::post};
use chrono::{DateTime, Utc};
use daemon_core::wire::{PushAccepted, ScreenSharingAsk, VncPassword, VncReport};
use reqwest::Url;
use static_assertions::assert_not_impl_any;
use uuid::Uuid;

use super::krfb::{Host, Tools};
use crate::config::home::Home;
use crate::hub::{HubClient, TIMEOUT};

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

/// A temporary computer: `bin/` holds the fakes, `config/` is the user's configuration folder,
/// and `systemctl.log` lists each call of the fake `systemctl`.
pub(super) struct Computer {
    dir: tempfile::TempDir,
    listener: std::net::TcpListener,
}

impl Computer {
    pub(super) fn new(with_krfb: bool, systemctl_status: u8) -> Self {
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

    pub(super) fn host(&self) -> Host {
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

    pub(super) fn calls(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("systemctl.log")).unwrap_or_default()
    }

    pub(super) fn home(&self) -> Home {
        Home::at(self.dir.path().join("daemon"))
    }
}

fn script(path: &PathBuf, body: &str) {
    std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A hub that keeps each report body and answers with `status`.
#[derive(Clone)]
pub(super) struct FakeHub {
    bodies: Arc<Mutex<Vec<serde_json::Value>>>,
    stale_first: Arc<Mutex<bool>>,
}

impl FakeHub {
    pub(super) async fn start(stale_first: bool) -> (Self, HubClient) {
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

    pub(super) fn bodies(&self) -> Vec<serde_json::Value> {
        self.bodies.lock().unwrap().clone()
    }
}

pub(super) fn device() -> Uuid {
    Uuid::from_u128(7)
}

pub(super) fn ask(request: Uuid) -> ScreenSharingAsk {
    ScreenSharingAsk { set_up: request }
}

pub(super) fn now() -> DateTime<Utc> {
    DateTime::UNIX_EPOCH
}
