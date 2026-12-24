//! H173 restore counterexamples. The first test uses only the H116 and H117 Hub path. The others
//! hold hostnames in the model of `ledger.rs` (its assumptions are there), for real Hub keys and
//! connections whose zones overlap. Delete those when the tests of a real hostname hold land. No
//! test makes an outbound connection or changes a route.

use axum::Router;
use uuid::Uuid;

use super::{
    CONFIRM, Hub, PUBLIC, PgPool, Value, agent_key, browser_token, code, confirmation, cookie,
    fixture_app, ledger::Draft, ledger::Ledger, ledger::Refusal, post, prepare, read,
    recovery::Store, recovery::back_up, recovery::receipts, recovery::restore, recovery::witnessed,
    requesters::DOCS, requesters::GIT, requesters::MEDIA, requesters::requesters, selected,
    set_operator, start,
};

const BOTH: [Store; 2] = [Store::Receipts, Store::Recovery];
const GUIDANCE: [&str; 2] = ["*.example.test", "*.apps.example.test"];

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

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_restoring_the_recovery_store_alone_erases_an_unguarded_hold(pool: PgPool) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::unguarded(&pool);
    back_up(&pool, Store::Recovery).await;
    let original = ledger
        .draft(hub.parent.draft(GIT, Uuid::new_v4()), None)
        .await
        .unwrap();
    let second = hub.child.draft("GIT.Apps.Example.Test.", Uuid::new_v4());
    assert_eq!(ledger.draft(second, None).await, Err(Refusal::Held));
    let wildcard = hub.child.draft("*.apps.example.test", Uuid::new_v4());
    assert_eq!(ledger.draft(wildcard, None).await, Err(Refusal::Invalid));

    restore(&pool, Store::Recovery).await;
    let duplicate = ledger.draft(second, None).await.unwrap();
    let mut both = [original, duplicate];
    both.sort();
    assert_eq!(receipts(&pool, GIT).await, both);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_outside_evidence_keeps_a_name_when_either_store_alone_is_restored(pool: PgPool) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::witnessed(&pool);
    for store in BOTH {
        let name = format!("{store:?}.apps.example.test").to_lowercase();
        back_up(&pool, store).await;
        let first = hub.parent.draft(&name, Uuid::new_v4());
        let original = ledger.draft(first, None).await.unwrap();
        restore(&pool, store).await;

        let spelled = format!("{}.", name.to_uppercase());
        let second = hub.child.draft(&spelled, Uuid::new_v4());
        assert_eq!(
            ledger.draft(second, None).await,
            Err(Refusal::NameUncertain),
            "{store:?}"
        );
        let sibling = format!("sibling-{name}");
        assert!(
            ledger
                .draft(hub.child.draft(&sibling, Uuid::new_v4()), None)
                .await
                .is_ok()
        );
        assert_eq!(hub.guidance().await, GUIDANCE);
        assert_eq!(ledger.draft(first, None).await, Ok(original), "{store:?}");
        assert_eq!(ledger.draft(second, None).await, Err(Refusal::Held));
        assert_eq!(receipts(&pool, &name).await, [original], "{store:?}");
    }
    let docs = hub.child.draft(DOCS, Uuid::new_v4());
    let unwitnessed = Ledger::without_witness(&pool);
    assert_eq!(
        unwitnessed.draft(docs, None).await,
        Err(Refusal::RecoveryUnverified)
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_a_store_row_without_a_witness_entry_withholds_every_draft(pool: PgPool) {
    let hub = requesters(&pool).await;
    // A writer without the witness, such as an older Hub, holds a name in both stores.
    let unwitnessed = hub.parent.draft(GIT, Uuid::new_v4());
    Ledger::unguarded(&pool)
        .draft(unwitnessed, None)
        .await
        .unwrap();
    let ledger = Ledger::witnessed(&pool);
    for withheld in [
        hub.parent.draft(DOCS, Uuid::new_v4()),
        hub.child.draft(MEDIA, Uuid::new_v4()),
    ] {
        assert_eq!(
            ledger.draft(withheld, None).await,
            Err(Refusal::RecoveryUnverified),
            "{withheld:?}"
        );
    }
    assert_eq!(hub.guidance().await, GUIDANCE);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_outside_evidence_refuses_the_retry_whose_ingress_receipt_a_restore_replaced(
    pool: PgPool,
) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::witnessed(&pool);
    let stores = [Store::Ingress, Store::Receipts, Store::Recovery];
    for store in stores {
        back_up(&pool, store).await;
    }
    let reviewed = hub.reviewed(&hub.parent, 1).await;
    let first = reviewed.draft(GIT, Uuid::new_v4());
    let original = ledger.draft(first, None).await.unwrap();
    for store in stores {
        restore(&pool, store).await;
    }

    // The Hub confirms another revision 2: the same preview digest, a new H116 receipt.
    let reissued = hub.reviewed(&hub.parent, 1).await;
    assert_eq!(reissued.snapshot, reviewed.snapshot);
    assert_ne!(reissued.ingress, reviewed.ingress);
    assert_eq!(ledger.draft(first, None).await, Err(Refusal::StaleEvidence));
    let renewed = Draft {
        ingress: reissued.ingress,
        ..first
    };
    for inexact in [renewed, reissued.draft(GIT, Uuid::new_v4())] {
        assert_eq!(
            ledger.draft(inexact, None).await,
            Err(Refusal::NameUncertain),
            "{inexact:?}"
        );
    }
    let sibling = reissued.draft(MEDIA, Uuid::new_v4());
    assert!(ledger.draft(sibling, None).await.is_ok());
    assert_eq!(witnessed(&pool, first.attempt).await, original);
    assert_eq!(receipts(&pool, GIT).await, Vec::<Uuid>::new());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_restoring_both_stores_lets_an_unguarded_retry_duplicate_the_receipt(pool: PgPool) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::unguarded(&pool);
    for store in BOTH {
        back_up(&pool, store).await;
    }
    let first = hub.parent.draft(GIT, Uuid::new_v4());
    let original = ledger.draft(first, None).await.unwrap();
    assert_eq!(ledger.draft(first, None).await, Ok(original));
    for store in BOTH {
        restore(&pool, store).await;
    }
    // The requester keeps the original receipt and gets a second one for the same attempt.
    let reissued = ledger.draft(first, None).await.unwrap();
    assert_ne!(reissued, original);
    assert_eq!(receipts(&pool, GIT).await, [reissued]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("hostname_holds"))
)]
async fn h173_outside_evidence_returns_the_original_receipt_only_to_the_exact_retry(pool: PgPool) {
    let hub = requesters(&pool).await;
    let ledger = Ledger::witnessed(&pool);
    for store in BOTH {
        back_up(&pool, store).await;
    }
    let first = hub.parent.draft(GIT, Uuid::new_v4());
    let original = ledger.draft(first, None).await.unwrap();
    for store in BOTH {
        restore(&pool, store).await;
    }
    for inexact in [
        hub.child.draft(GIT, Uuid::new_v4()),
        hub.parent.draft(GIT, Uuid::new_v4()),
        Draft {
            snapshot: &hub.child.snapshot,
            ..first
        },
        Draft {
            connection: hub.child.connection_id,
            ingress: hub.child.ingress,
            ..first
        },
    ] {
        assert_eq!(
            ledger.draft(inexact, None).await,
            Err(Refusal::NameUncertain),
            "{inexact:?}"
        );
    }
    assert!(
        ledger
            .draft(hub.child.draft(MEDIA, Uuid::new_v4()), None)
            .await
            .is_ok()
    );
    assert_eq!(ledger.draft(first, None).await, Ok(original));
    assert_eq!(receipts(&pool, GIT).await, [original]);
}
