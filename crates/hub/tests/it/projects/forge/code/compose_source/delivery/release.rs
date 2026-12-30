//! H178 model at the release point: what the Hub does today when no check applies.
//! The model and its assumptions are in the parent module.

use super::{COMPOSE, ENVIRONMENT, Fixture, PgPool, StatusCode, Uuid, sha, stage};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_negative_control_an_ordinary_apply_reaches_a_replaced_enrollment(pool: PgPool) {
    // With no receipt there is no mark, and the candidate check stays out. The existing release
    // path binds the device, holder and attempt, not the enrollment that claimed the attempt.
    let fixture = Fixture::new(&pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let queued = fixture.queue(Uuid::now_v7(), ENVIRONMENT).await;
    assert!(queued["errors"].is_null(), "{queued}");
    let item = fixture.preparing().await;
    let daemon = fixture.replace_enrollment().await;
    for (purpose, value) in [("compose_file", COMPOSE), ("environment_file", ENVIRONMENT)] {
        let (status, body) = fixture.release(&daemon, &item, purpose).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["value"], value);
    }
    assert_eq!(fixture.refusal().await, None);
}
