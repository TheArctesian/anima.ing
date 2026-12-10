//! A done apply adds a Docker check for each service and a web interface entry for each port
//! past the machine, once (HOST-008, R-212).

use anima_hub::fleet::events::Actor;
use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use super::{
    ENVIRONMENT, PVE_01, Work, enqueue_file, fetch_for, final_report, hosting, preparing, released,
    report_of,
};

const PUBLISHING: &str = concat!(
    "services:\n",
    "  web:\n",
    "    image: example/web:1\n",
    "    environment:\n",
    "      VALUE: ${VALUE}\n",
    "    ports:\n",
    "      - target: 80\n",
    "        published: 8080\n",
    "      - target: 81\n",
    "        published: 8081\n",
    "        host_ip: 127.0.0.1\n",
    "  worker:\n",
    "    image: example/worker:1\n",
);

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_008_a_done_apply_adds_a_check_for_each_service_and_an_entry_for_a_network_port(
    pool: PgPool,
) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue_file(&work, PVE_01, (true, Actor::for_tests()), PUBLISHING)
        .await
        .unwrap();
    let (_, item) = work.claim(&daemon, &hosting(PVE_01, &json!([]))).await;
    preparing(&work, &daemon, &item).await;
    released(
        &work,
        &daemon,
        &fetch_for(&item, "compose_file"),
        PUBLISHING,
    )
    .await;
    released(
        &work,
        &daemon,
        &fetch_for(&item, "environment_file"),
        ENVIRONMENT,
    )
    .await;
    for state in ["running", "finishing"] {
        assert_eq!(
            work.report(&daemon, &report_of(&item, state)).await.0,
            StatusCode::OK
        );
    }
    let mut done = final_report(&item, "done");
    done["result"]["health"] = json!("healthy");
    for _ in 0..2 {
        assert_eq!(work.report(&daemon, &done).await.0, StatusCode::OK);
    }

    let containers: Vec<String> = sqlx::query_scalar(
        "SELECT config ->> 'container' FROM checks.checks \
         WHERE device_id = $1::uuid AND type = 'docker' ORDER BY 1",
    )
    .bind(PVE_01)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        containers,
        [
            "anima-0190a000000070008002000000000003-web-1",
            "anima-0190a000000070008002000000000003-worker-1",
        ]
    );
    let host: String = sqlx::query_scalar("SELECT host FROM devices.devices WHERE id = $1::uuid")
        .bind(PVE_01)
        .fetch_one(&pool)
        .await
        .unwrap();
    let entries: Vec<(String, String)> = sqlx::query_as(
        "SELECT label, url FROM web_interfaces.interfaces WHERE device_id = $1::uuid",
    )
    .bind(PVE_01)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        entries,
        [("web".to_owned(), format!("http://{host}:8080/"))]
    );
}
