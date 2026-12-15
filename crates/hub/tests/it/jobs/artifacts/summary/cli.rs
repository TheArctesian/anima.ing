//! An explicit local binary for the disposable cross-crate check.
//! Set A2S_FIXTURE_CLI to the matching CLI built with disposable-a2s.
use super::{Case, Value, json};
use std::{os::unix::fs::PermissionsExt, path::Path};

async fn run(exe: &Path, home: &Path, url: &str, token: &str) -> std::process::Output {
    tokio::process::Command::new(exe)
        .env_clear()
        .env("HOME", home)
        .env("ANIMA_HUB", url)
        .env("ANIMA_TOKEN", token)
        .current_dir(home)
        .args([
            "project",
            "build",
            "retained-summary",
            "request.json",
            "--json",
        ])
        .output()
        .await
        .unwrap()
}

pub(super) async fn exercise(case: &Case) {
    let Some(file) = std::env::var_os("A2S_FIXTURE_CLI") else {
        return;
    };
    let exe = std::path::PathBuf::from(file);
    assert!(exe.is_absolute());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let app = case.app.clone();
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    });
    let private = tempfile::tempdir().unwrap();
    let home = private.path();
    std::fs::set_permissions(home, std::fs::Permissions::from_mode(0o700)).unwrap();
    let intent = home.join("request.json");
    let mut saved =
        json!({"version":1,"operator":case.owner,"origin":url,"input":case.input["input"]});
    std::fs::write(&intent, saved.to_string()).unwrap();
    std::fs::set_permissions(&intent, std::fs::Permissions::from_mode(0o600)).unwrap();
    for token in [&case.token, &case.linked] {
        let output = run(&exe, home, &url, token).await;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result, case.expected);
    }
    for (token, operator) in [
        (&case.agent, case.owner.as_str()),
        (&case.linked, "someone-else"),
    ] {
        saved["operator"] = json!(operator);
        std::fs::write(&intent, saved.to_string()).unwrap();
        let output = run(&exe, home, &url, token).await;
        assert!(!output.status.success());
        assert_eq!(output.stdout.len(), 0);
    }
    server.abort();
    println!("A2s CLI checked direct and linked sessions, agent refusal and owner change");
}
