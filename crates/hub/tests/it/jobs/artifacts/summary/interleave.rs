//! Pause after archive verification, without allowing a client to request the pause.
use super::{Case, PERMITTED, PgPool, Response, StatusCode, refused, request, send};
use tokio::sync::{mpsc, oneshot};

struct Held {
    resume: oneshot::Sender<()>,
    task: tokio::task::JoinHandle<Response>,
}
impl Held {
    async fn start(case: &Case) -> Self {
        let (barrier, mut receiver) = mpsc::channel::<oneshot::Sender<()>>(1);
        let mut req = request(&case.linked, &case.input);
        req.extensions_mut().insert(barrier);
        let app = case.app.clone();
        let task = tokio::spawn(async move { send(&app, req, PERMITTED).await });
        let resume = receiver.recv().await.unwrap();
        Self { resume, task }
    }

    async fn end(self, code: StatusCode) {
        self.resume.send(()).unwrap();
        refused(self.task.await.unwrap(), code).await;
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn a2s_reauthorizes_after_verification(pool: PgPool) {
    let case = Case::new(pool).await;
    let held = Held::start(&case).await;
    sqlx::query("update projects.repositories set external_id='32'")
        .execute(&case.pool)
        .await
        .unwrap();
    held.end(StatusCode::NOT_FOUND).await;
    sqlx::query("update projects.repositories set external_id='31'")
        .execute(&case.pool)
        .await
        .unwrap();
    let held = Held::start(&case).await;
    sqlx::query(
        "update access.api_tokens set expires_at=$1 where id in
        (select parent_id from access.api_tokens where kind='command_line')",
    )
    .bind(crate::hub::start())
    .execute(&case.pool)
    .await
    .unwrap();
    held.end(StatusCode::FORBIDDEN).await;
    case.pool.close().await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn a2s_replacement_and_cancellation_do_not_leak_storage(pool: PgPool) {
    let case = Case::new(pool).await;
    let first = Held::start(&case).await;
    let second = Held::start(&case).await;
    let req = request(&case.token, &case.input);
    refused(
        send(&case.app, req, PERMITTED).await,
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .await;
    first.task.abort();
    assert!(first.task.await.unwrap_err().is_cancelled());
    case.positive(&case.token).await;
    let file = case.archive().join("archive.oci");
    let copy = file.with_extension("new");
    std::fs::copy(&file, &copy).unwrap();
    std::fs::rename(copy, &file).unwrap();
    second.end(StatusCode::NOT_FOUND).await;
    let third = Held::start(&case).await;
    let receipt = case.archive().join("receipt.json");
    let mut content: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&receipt).unwrap()).unwrap();
    content["id"] = serde_json::json!(uuid::Uuid::now_v7());
    std::fs::write(receipt, content.to_string()).unwrap();
    third.end(StatusCode::NOT_FOUND).await;
    std::fs::write(&file, b"invalid").unwrap();
    refused(
        send(&case.app, request(&case.linked, &case.input), PERMITTED).await,
        StatusCode::NOT_FOUND,
    )
    .await;
    case.pool.close().await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn a2s_network_withdrawal_overrides_cached_edge_admission(pool: PgPool) {
    let case = Case::new(pool).await;
    let held = Held::start(&case).await;
    sqlx::query("delete from access.permitted_networks")
        .execute(&case.pool)
        .await
        .unwrap();
    held.end(StatusCode::FORBIDDEN).await;
    case.pool.close().await;
}
