use super::*;
use crate::daemon::harness::OUTSIDE;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn a2s_never_caches_early_denials_and_caps_input(pool: PgPool) {
    let case = Case::new(pool).await;
    let make = || request(&case.token, &case.input);
    let denied = send(&case.app, make(), OUTSIDE).await;
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    assert_eq!(denied.headers()[header::CACHE_CONTROL], "private, no-store");
    let mut wrong = make();
    *wrong.method_mut() = axum::http::Method::GET;
    refused(
        send(&case.app, wrong, PERMITTED).await,
        StatusCode::METHOD_NOT_ALLOWED,
    )
    .await;
    let mut media = make();
    media.headers_mut().remove(header::CONTENT_TYPE);
    refused(
        send(&case.app, media, PERMITTED).await,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
    )
    .await;
    let mut anonymous = make();
    anonymous.headers_mut().remove(header::AUTHORIZATION);
    anonymous.headers_mut().insert(
        header::COOKIE,
        header::HeaderValue::from_str(&format!("__Host-anima={}", case.token)).unwrap(),
    );
    refused(
        send(&case.app, anonymous, PERMITTED).await,
        StatusCode::UNAUTHORIZED,
    )
    .await;

    // Keep duplicate fields intact on the wire, even when both values agree.
    for field in ["attempt", "commit"] {
        let mut duplicate = make();
        let key = format!(r#""{field}":"#);
        let value = if field == "attempt" {
            &case.input[field]
        } else {
            &case.input["input"][field]
        };
        let body = case
            .input
            .to_string()
            .replacen(&key, &format!("{key}{value},{key}"), 1);
        *duplicate.body_mut() = Body::from(body);
        refused(
            send(&case.app, duplicate, PERMITTED).await,
            StatusCode::BAD_REQUEST,
        )
        .await;
    }

    let padded = |length| {
        let mut req = make();
        let mut data = case.input.to_string().into_bytes();
        data.resize(length, b' ');
        *req.body_mut() = Body::from(data);
        req
    };
    let ok = send(&case.app, padded(4096), PERMITTED).await;
    assert_eq!(ok.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(ok.into_body(), 256).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        case.expected
    );
    refused(
        send(&case.app, padded(4097), PERMITTED).await,
        StatusCode::BAD_REQUEST,
    )
    .await;
    case.pool.close().await;
}
