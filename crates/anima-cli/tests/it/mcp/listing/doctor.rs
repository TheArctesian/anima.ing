//! The diagnostic crosses the real subprocess and MCP boundaries, without a real credential.

use super::super::session::{API_KEY, hub};
use crate::kit::Anima;

#[tokio::test]
async fn mi7_doctor_uses_the_stored_login_and_makes_no_tool_call() {
    let hub = hub().await;
    let anima = Anima::new();
    let login = anima
        .run_with_input(
            &["auth", "login", "--with-token", "--hub", &hub.origin],
            API_KEY,
        )
        .await;
    assert_eq!(login.code, 0, "{login:?}");
    let report = anima
        .run(&["mcp", "doctor", "--hub", &hub.origin, "--json"])
        .await;
    assert_eq!(report.code, 0, "{report:?}");
    let value = report.json();
    assert_eq!(value["state"], "ready");
    assert!(value["tools"].as_u64().is_some_and(|count| count > 0));
    assert!(
        (hub.seen().iter())
            .all(|request| matches!(request.operation.as_str(), "Me" | "KeyPermissions"))
    );
    assert!(!report.stdout.contains(API_KEY));
    assert!(!report.stderr.contains(API_KEY));
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn cmd_012_an_unreachable_key_store_is_not_reported_as_signed_out() {
    let anima = Anima::new();
    let bus = anima.config_dir().join("no-session-bus");
    let output = anima
        .command(env!("CARGO_BIN_EXE_anima"))
        .env_remove("ANIMA_TOKEN_STORE")
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", bus.display()),
        )
        .args(["--json", "--hub", "https://hub.example", "auth", "status"])
        .output()
        .await
        .unwrap();
    assert_eq!(output.status.code(), Some(7));
    let error: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["error"]["code"], "UNAVAILABLE");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("key store")
    );
    assert!(error["error"]["hint"].as_str().unwrap().contains("desktop"));
    assert_eq!(output.stdout, b"");
}
