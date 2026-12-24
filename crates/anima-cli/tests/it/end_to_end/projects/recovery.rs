//! A2r: disposable identities, a local forge and a local Hub. No build worker.
mod follow;
use super::{Anima, PgPool, RealHub, github, json, key_file, synced, words};
use crate::kit::fake_hub::{FakeHub, data, refusal};

const REPOSITORY: &str = "0190a000-0000-7000-8002-000000000002";
const COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const LOOKUP: &str = "SourceBuildRecovery";

async fn queue(cli: &Anima, repo: &str, path: &str) -> crate::kit::Outcome {
    cli.run(&[
        "project",
        "build",
        "queue",
        repo,
        COMMIT,
        "--target",
        "linux-x86_64",
        "--save-request",
        path,
        "--json",
    ])
    .await
}

async fn recover(cli: &Anima, path: &str) -> crate::kit::Outcome {
    cli.run(&["project", "build", "recover", path, "--json"])
        .await
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2r_saved_request_recovers_in_a_new_cli_process(pool: PgPool) {
    let (hub, stub) = RealHub::with_github(pool.clone()).await;
    github::repositories(&stub, &["me/site"]);
    let token = hub.login_token().await;
    let cli = hub.anima().with("ANIMA_TOKEN", &token);
    assert_eq!(cli.run(&words("extension on projects")).await.code, 0);
    let folder = tempfile::tempdir().unwrap();
    let key = key_file(&folder);
    let connect = format!(
        "source connect github --label mine --app-id 4242 --installation-id 77 --from-file {} --json",
        key.display()
    );
    assert_eq!(cli.run(&words(&connect)).await.code, 0);
    assert_eq!(cli.run(&words("source sync mine")).await.code, 0);
    assert_eq!(synced(&cli, 1).await, ["site"]);
    let repository: String =
        sqlx::query_scalar("update projects.repositories set private=false returning id::text")
            .fetch_one(&pool)
            .await
            .unwrap();
    let file = folder.path().join("request.json");
    let path = file.to_str().unwrap();
    let queued = follow::submit(&cli, &repository, path).await;
    assert_eq!(queued.code, 0, "{queued:?}");
    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(!saved.contains(&token));
    let same = hub.anima().with("ANIMA_TOKEN", &hub.login_token().await);
    let found = recover(&same, path).await;
    assert_eq!(found.code, 0, "{found:?}");
    assert_eq!(queued.json()["id"], found.json()["id"]);
    let pending = follow::follow(&same, path, "2").await;
    assert_eq!(pending.code, 0, "{pending:?}");
    assert_eq!(pending.json(), found.json());
    follow::by_id(&hub, &token, pending.json()).await;
    assert_ne!(queue(&same, &repository, path).await.code, 0);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), saved);
    sqlx::query("delete from jobs.source_build_submissions")
        .execute(&pool)
        .await
        .unwrap();
    let lost = recover(&same, path).await;
    assert_ne!(lost.code, 0);
    assert!(lost.stderr.contains("uncertain"));
    assert_eq!(
        sqlx::query_scalar::<_, i64>("select count(*) from jobs.jobs")
            .fetch_one(&pool)
            .await
            .unwrap(),
        1
    );
}

fn client(hub: &FakeHub) -> Anima {
    Anima::new()
        .with("ANIMA_HUB", &hub.origin)
        .with("ANIMA_TOKEN", "fake-operator")
}

#[tokio::test]
async fn a2r_unsupported_hub_or_refused_access_cannot_submit() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("request.json");
    for code in ["VALIDATION", "FORBIDDEN", "UNAVAILABLE"] {
        let hub = FakeHub::start().await;
        hub.answer(LOOKUP, refusal(code, "No recovery"));
        let result = queue(&client(&hub), REPOSITORY, file.to_str().unwrap()).await;
        assert_ne!(result.code, 0);
        assert!(
            result.stderr.contains("No build was submitted"),
            "{result:?}"
        );
        assert!(!file.exists());
        assert_eq!(hub.seen().len(), 1);
        assert_eq!(hub.seen()[0].operation, LOOKUP);
    }
}

#[tokio::test]
async fn a2r_a_lost_submission_reply_is_never_retried() {
    let hub = FakeHub::start().await;
    let cli = client(&hub);
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("request.json");
    let path = file.to_str().unwrap();
    let absent = data(json!({"me":{"id":"actor-a"},"sourceBuildRecovery":null}));
    hub.answer(LOOKUP, absent.clone())
        .answer("SourceBuildQueue", json!({}))
        .answer(
            "Me",
            data(json!({"me":{"id":"actor-a","username":"one","totpEnabled":false}})),
        )
        .answer(LOOKUP, absent)
        .answer(
            "Me",
            data(json!({"me":{"id":"actor-b","username":"two","totpEnabled":false}})),
        );
    assert_ne!(queue(&cli, REPOSITORY, path).await.code, 0);
    assert!(file.exists());
    assert_ne!(recover(&cli, path).await.code, 0);
    let seen = hub.seen();
    assert_eq!(seen.len(), 4);
    assert_eq!(seen[0].variables, seen[1].variables);
    assert_eq!(seen[1].variables, seen[3].variables);
    assert!(seen[1].variables["input"]["request"].is_string());
    assert_eq!(seen[2].operation, "Me");
    assert_eq!(seen[3].operation, LOOKUP);
    let switched = recover(&cli, path).await;
    assert_ne!(switched.code, 0);
    assert!(switched.stderr.contains("uncertain"), "{switched:?}");
    assert_eq!(hub.seen().len(), 5);
    assert_eq!(hub.seen()[4].operation, "Me");
    assert!(!hub.seen()[4].variables.to_string().contains(COMMIT));
    let other = FakeHub::start().await;
    assert_ne!(recover(&client(&other), path).await.code, 0);
    assert!(other.seen().is_empty());
    let original = std::fs::read_to_string(&file).unwrap();
    for bad in [
        "{".to_string(),
        "x".repeat(4097),
        original.replace(COMMIT, &"0".repeat(40)),
    ] {
        std::fs::write(&file, bad).unwrap();
        assert_ne!(recover(&cli, path).await.code, 0);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::write(&file, original).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_ne!(recover(&cli, path).await.code, 0);
    }
    assert_eq!(hub.seen().len(), 5);
}

#[tokio::test]
async fn a2r_relative_request_survives_a_change_of_process() {
    let hub = FakeHub::start().await;
    let cli = client(&hub);
    let folder = tempfile::tempdir().unwrap();
    let absent = data(json!({"me":{"id":"actor-a"},"sourceBuildRecovery":null}));
    hub.answer(LOOKUP, absent.clone())
        .answer("SourceBuildQueue", json!({}))
        .answer(
            "Me",
            data(json!({"me":{"id":"actor-a","username":"one","totpEnabled":false}})),
        )
        .answer(LOOKUP, absent);
    let run = |args: &[&str]| {
        let mut cmd = cli.command(env!("CARGO_BIN_EXE_anima"));
        cmd.current_dir(folder.path())
            .args(["project", "build"])
            .args(args);
        cmd
    };
    let lost = run(&[
        "queue",
        REPOSITORY,
        COMMIT,
        "--target",
        "linux-x86_64",
        "--save-request",
        "request.json",
    ])
    .output()
    .await
    .unwrap();
    assert!(!lost.status.success());
    assert!(folder.path().join("request.json").is_file());
    let uncertain = run(&["recover", "./request.json"]).output().await.unwrap();
    assert!(!uncertain.status.success());
    assert!(String::from_utf8_lossy(&uncertain.stderr).contains("uncertain"));
    let seen = hub.seen();
    assert_eq!(seen.len(), 4);
    assert_eq!(seen[1].operation, "SourceBuildQueue");
    assert_eq!(seen[3].operation, LOOKUP);
    assert_eq!(seen[1].variables, seen[3].variables);
}

#[cfg(unix)]
#[tokio::test]
async fn a2s_older_hub_never_falls_back_to_archive_or_submission() {
    use std::os::unix::fs::PermissionsExt as _;
    let hub = FakeHub::start().await;
    let cli = client(&hub);
    let home = tempfile::tempdir().unwrap();
    std::fs::set_permissions(home.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let file = home.path().join("private.json");
    let intent = json!({"version":1,"origin":hub.origin,"operator":"actor-a",
        "input":{"request":"0190a000-0000-7000-8002-000000000004","repository":REPOSITORY,
            "commit":COMMIT,"target":"LINUX_X86_64","strategy":"AUTO"}});
    std::fs::write(&file, intent.to_string()).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    hub.answer("Me",data(json!({"me":{"id":"actor-a","username":"one","totpEnabled":false}})))
        .answer(LOOKUP,data(json!({"me":{"id":"actor-a"},
            "sourceBuildRecovery":{"id":"0190a000-0000-7000-8002-000000000005","state":"done","attempt":1}})));
    let outcome = cli
        .run(&[
            "project",
            "build",
            "retained-summary",
            file.to_str().unwrap(),
            "--json",
        ])
        .await;
    assert_ne!(outcome.code, 0);
    assert_eq!(outcome.stdout, "");
    assert!(outcome.stderr.contains("evidence is unavailable"));
    assert!(!outcome.stderr.contains(COMMIT));
    let seen = hub.seen();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].operation, "Me");
    assert_eq!(seen[1].operation, LOOKUP);
}
