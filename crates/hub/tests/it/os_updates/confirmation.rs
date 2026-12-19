use serde_json::json;
use sqlx::PgPool;

use crate::hub::{Hub, set_operator, start};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn remote_os_restart_requires_confirmation_and_a_review_before_contacting_a_device(
    pool: PgPool,
) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let token = hub.token().await;
    let query = "mutation($action: OsUpdateAction!, $confirmed: Boolean!, $revision: String) {
        requestDeviceOsUpdate(deviceId: \"00000000-0000-0000-0000-000000000001\",
        input: {action: $action, confirmed: $confirmed, reviewRevision: $revision}) }";
    let review = "a".repeat(64);
    for action in ["ACTIVATE", "ROLLBACK", "SCHEDULE"] {
        for (confirmed, revision, expected) in [
            (
                false,
                Some(review.as_str()),
                "Confirm restarting the device first.",
            ),
            (true, None, "Review the current update before restarting."),
            (
                true,
                Some("wrong-shape"),
                "Review the current update before restarting.",
            ),
        ] {
            let answer = hub
                .post(
                    Some(&token),
                    query,
                    json!({
                        "action": action, "confirmed": confirmed, "revision": revision,
                    }),
                )
                .await;
            assert_eq!(answer["errors"][0]["extensions"]["code"], "VALIDATION");
            assert_eq!(answer["errors"][0]["message"], expected);
        }
        let query = if action == "SCHEDULE" {
            query.replace(
                "reviewRevision: $revision",
                r#"reviewRevision: $revision, startsAt: "1900000000", endsAt: "1900003600""#,
            )
        } else {
            query.to_owned()
        };
        let valid = hub
            .post(
                Some(&token),
                &query,
                json!({
                    "action": action, "confirmed": true, "revision": review,
                }),
            )
            .await;
        assert_eq!(valid["errors"][0]["extensions"]["code"], "NOT_FOUND");
    }
}

/// R-905: the automatic switch needs no restart confirmation and refuses a restart review.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_905_the_automatic_switch_takes_no_review(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let token = hub.token().await;
    let query = "mutation($action: OsUpdateAction!, $revision: String) {
        requestDeviceOsUpdate(deviceId: \"00000000-0000-0000-0000-000000000001\",
        input: {action: $action, reviewRevision: $revision}) }";
    for action in ["AUTOMATIC_ON", "AUTOMATIC_OFF"] {
        let reviewed = hub
            .post(
                Some(&token),
                query,
                json!({ "action": action, "revision": "a".repeat(64) }),
            )
            .await;
        assert_eq!(
            reviewed["errors"][0]["extensions"]["code"], "VALIDATION",
            "{action}"
        );
        let plain = hub
            .post(Some(&token), query, json!({ "action": action }))
            .await;
        assert_eq!(
            plain["errors"][0]["extensions"]["code"], "NOT_FOUND",
            "{action}"
        );
    }
}
