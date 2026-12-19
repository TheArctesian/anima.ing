//! A2f: resume the same private intent without replaying its submission.
use super::{Anima, FakeHub, LOOKUP, REPOSITORY, client, data, json, queue};
use serde_json::Value;

const JOB: &str = "0190a000-0000-7000-8002-000000000005";

pub(super) async fn follow(cli: &Anima, path: &str, checks: &str) -> crate::kit::Outcome {
    cli.run(&[
        "project", "build", "recover", path, "--checks", checks, "--json",
    ])
    .await
}

async fn saved(hub: &FakeHub, path: &str, rows: [(&str, Value); 2]) -> Anima {
    let cli = client(hub);
    hub.answer(
        LOOKUP,
        data(json!({"me":{"id":"actor-a"},"sourceBuildRecovery":null})),
    )
    .answer("SourceBuildQueue", json!({}));
    for (actor, row) in rows {
        answer(hub, actor, &row);
    }
    assert_ne!(queue(&cli, REPOSITORY, path).await.code, 0);
    assert!(std::path::Path::new(path).exists());
    cli
}

fn answer(hub: &FakeHub, operator: &str, value: &Value) {
    hub.answer(
        "Me",
        data(json!({"me":{"id":operator,"username":"one","totpEnabled":false}})),
    )
    .answer(
        LOOKUP,
        data(json!({"me":{"id":operator},"sourceBuildRecovery":value})),
    );
}

fn pending() -> Value {
    json!({"id":JOB,"state":"running","attempt":1})
}

#[tokio::test]
async fn a2f_one_output_for_the_same_request_across_worker_attempts() {
    let hub = FakeHub::start().await;
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("request.json");
    let path = file.to_str().unwrap();
    let done = json!({"id":JOB,"state":"done","attempt":2});
    let cli = saved(
        &hub,
        path,
        [("actor-a", pending()), ("actor-a", done.clone())],
    )
    .await;
    let original = std::fs::read(&file).unwrap();
    let result = follow(&cli, path, "20").await;
    assert_eq!(result.code, 0, "{result:?}");
    assert_eq!(result.json(), done);
    let seen = hub.seen();
    assert_eq!(seen.len(), 6);
    for pair in seen[2..].as_chunks::<2>().0 {
        assert_eq!(pair[0].operation, "Me");
        assert_eq!(pair[1].operation, LOOKUP);
        assert_eq!(pair[1].variables, seen[0].variables);
    }
    assert_eq!(original, std::fs::read(file).unwrap());
}

#[tokio::test]
async fn a2f_missing_or_changed_binding_withholds_the_old_status() {
    for (actor, row, reads) in [
        ("actor-b", pending(), 5),
        (
            "actor-a",
            json!({"id":JOB,"state":"invalid","attempt":1}),
            6,
        ),
        ("actor-a", json!({"id":JOB,"state":"done","attempt":-1}), 6),
        ("actor-a", Value::Null, 6),
        (
            "actor-a",
            json!({"id": REPOSITORY,"state":"done","attempt":1}),
            6,
        ),
    ] {
        let hub = FakeHub::start().await;
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("request.json");
        let path = file.to_str().unwrap();
        let cli = saved(&hub, path, [("actor-a", pending()), (actor, row)]).await;
        let result = follow(&cli, path, "3").await;
        assert_ne!(result.code, 0);
        assert!(result.stderr.contains("uncertain"), "{result:?}");
        result.assert_never_shows(JOB);
        assert_eq!(hub.seen().len(), reads);
    }
}

#[tokio::test]
async fn a2f_invalid_limits_make_no_reads_and_terminal_failures_stop() {
    let hub = FakeHub::start().await;
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("request.json");
    let path = file.to_str().unwrap();
    let rows =
        ["failed", "stopped"].map(|state| ("actor-a", json!({"id":JOB,"state":state,"attempt":1})));
    let cli = saved(&hub, path, rows).await;
    for count in ["0", "21"] {
        assert_ne!(follow(&cli, path, count).await.code, 0);
    }
    assert_eq!(hub.seen().len(), 2);
    for state in ["failed", "stopped"] {
        let row = json!({"id":JOB,"state":state,"attempt":1});
        assert_eq!(follow(&cli, path, "20").await.json(), row);
    }
    assert_eq!(hub.seen().len(), 6);
}

/// The operator keeps the file. A read-only MCP session needs only the public job ID.
pub(super) async fn by_id(hub: &crate::kit::real_hub::RealHub, token: &str, saved: Value) {
    let id = saved["id"].as_str().unwrap();
    let cli = hub.anima().with("ANIMA_TOKEN", token);
    let result = cli
        .run(&["job", "get", id, "--checks", "1", "--json"])
        .await;
    assert_eq!(result.code, 0, "{result:?}");
    let expected = json!({"job":{"id":id,"state":"QUEUED","attempt":saved["attempt"]}});
    assert_eq!(result.json(), expected);
    let desk = crate::mcp::session::Desk::on(hub.anima());
    let (mut session, _) = desk
        .start_at(
            &hub.origin,
            token,
            &["--read-only", "--toolsets", "projects"],
        )
        .await;
    let answer = session
        .call("anima_job_get", json!({"id":id,"checks":1}))
        .await;
    assert_eq!(answer["isError"], false, "{answer}");
    assert_eq!(answer["structuredContent"], json!({"job":expected}));
    session.finish().await;
}

pub(super) async fn submit(cli: &Anima, repository: &str, path: &str) -> crate::kit::Outcome {
    cli.run(&[
        "project",
        "build",
        "queue",
        repository,
        super::COMMIT,
        "--target",
        "linux-x86_64",
        "--save-request",
        path,
        "--checks",
        "2",
        "--json",
    ])
    .await
}

fn acknowledge(hub: &FakeHub, reply: Value) {
    hub.answer(
        LOOKUP,
        data(json!({"me":{"id":"actor-a"},"sourceBuildRecovery":null})),
    )
    .answer("SourceBuildQueue", reply);
}

#[tokio::test]
async fn a2l_submit_once_and_read_only_the_acknowledged_job() {
    let hub = FakeHub::start().await;
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("request.json");
    acknowledge(&hub, data(json!({"queueSourceBuild":pending()})));
    answer(&hub, "actor-a", &pending());
    let done = json!({"id":JOB,"state":"done","attempt":1});
    answer(&hub, "actor-a", &done);
    let result = submit(&client(&hub), REPOSITORY, file.to_str().unwrap()).await;
    assert_eq!(result.code, 0, "{result:?}");
    assert_eq!(result.json(), done);
    let seen = hub.seen();
    assert_eq!(seen.len(), 6);
    assert_eq!(seen[1].operation, "SourceBuildQueue");
    for index in [0, 3, 5] {
        assert_eq!(seen[index].operation, LOOKUP);
        assert_eq!(seen[index].variables, seen[1].variables);
    }
}

#[tokio::test]
async fn a2l_missing_reply_or_different_job_never_resubmits() {
    for lost in [true, false] {
        let hub = FakeHub::start().await;
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("request.json");
        if lost {
            acknowledge(&hub, json!({}));
        } else {
            acknowledge(&hub, data(json!({"queueSourceBuild":pending()})));
            answer(
                &hub,
                "actor-a",
                &json!({"id":REPOSITORY,"state":"done","attempt":1}),
            );
        }
        let result = submit(&client(&hub), REPOSITORY, file.to_str().unwrap()).await;
        assert_ne!(result.code, 0);
        assert!(result.stderr.contains("uncertain"), "{result:?}");
        assert!(file.exists());
        assert_eq!(hub.seen().len(), if lost { 2 } else { 4 });
    }
}

#[tokio::test]
async fn a2l_checks_require_a_saved_request_and_a_bounded_count() {
    let hub = FakeHub::start().await;
    let cli = client(&hub);
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("request.json");
    for checks in ["0", "21", "1"] {
        let mut args = vec![
            "project",
            "build",
            "queue",
            REPOSITORY,
            super::COMMIT,
            "--target",
            "linux-x86_64",
            "--checks",
            checks,
        ];
        if checks != "1" {
            args.extend(["--save-request", file.to_str().unwrap()]);
        }
        assert_ne!(cli.run(&args).await.code, 0);
        assert!(!file.exists());
        assert!(hub.seen().is_empty());
    }
}

#[tokio::test]
async fn a2l_ambiguous_submission_preserves_recovery_but_explicit_denial_stays_visible() {
    for code in ["INTERNAL", "UNAVAILABLE", "FORBIDDEN"] {
        let hub = FakeHub::start().await;
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("request.json");
        acknowledge(&hub, super::refusal(code, "Build refused"));
        let result = submit(&client(&hub), REPOSITORY, file.to_str().unwrap()).await;
        assert_ne!(result.code, 0);
        let message = if code == "FORBIDDEN" {
            "Build refused"
        } else {
            "project build recover"
        };
        assert!(result.stderr.contains(message), "{result:?}");
        assert_eq!(hub.seen().len(), 2);
        assert!(file.exists());
    }
}
