//! H173 restore counterexample on the H116 and H117 Hub path. It makes no outbound connection
//! and changes no route.

use axum::Router;

use super::{
    CONFIRM, Hub, PUBLIC, PgPool, Value, agent_key, browser_token, code, confirmation, cookie,
    fixture_app, post, prepare, read, selected, set_operator, start,
};

async fn confirm_second_revision(
    app: &Router,
    headers: &[(&str, &str)],
    key: &str,
    connection: &Value,
) -> Value {
    let proposal = prepare(app, key, connection, Some(1)).await;
    let confirmed = post(app, headers, CONFIRM, confirmation(&proposal))
        .await
        .json();
    let receipt = &confirmed["data"]["selectHostingDomainIngress"];
    assert_eq!(receipt["revision"], 2, "{confirmed}");
    receipt["id"].clone()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h173_restored_ingress_records_reissue_revision_two_under_the_same_preview_digest(
    pool: PgPool,
) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let (_, key) = agent_key(&hub, &login, "ingress requester", true).await;
    let app = fixture_app(&pool, Some("8.8.8.8"), true);
    let browser = cookie(&browser_token(&app).await);
    let headers = [("origin", PUBLIC), ("cookie", browser.as_str())];
    let connection = selected(&app, &headers, &key, "example.test").await;
    let backup =
        "create table hosting_domains.ingress_backup as table hosting_domains.ingress_requests";
    sqlx::query(backup).execute(&pool).await.unwrap();
    let first = confirm_second_revision(&app, &headers, &key, &connection).await;
    let before = read(&app, &key, &connection, 2).await;
    assert_eq!(
        before["data"]["hostingDomainWildcardPreview"]["ingressRevision"],
        2
    );

    let mut tx = pool.begin().await.unwrap();
    for statement in [
        "delete from hosting_domains.ingress_requests",
        "insert into hosting_domains.ingress_requests table hosting_domains.ingress_backup",
    ] {
        sqlx::query(statement).execute(&mut *tx).await.unwrap();
    }
    tx.commit().await.unwrap();
    assert_eq!(code(&read(&app, &key, &connection, 2).await), "CONFLICT");
    let older = read(&app, &key, &connection, 1).await;
    assert_eq!(
        older["data"]["hostingDomainWildcardPreview"]["state"],
        "DESIRED_RECORD"
    );

    // The Hub cannot see the restore. It confirms another revision 2, and the preview digest
    // stays the same for a different receipt, so the digest cannot authorize a change. This pins
    // today's hazard: invert it when H118 binds the receipt.
    let second = confirm_second_revision(&app, &headers, &key, &connection).await;
    assert_ne!(second, first);
    assert_eq!(read(&app, &key, &connection, 2).await, before);
}
