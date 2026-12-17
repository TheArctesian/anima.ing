//! A5b. The Hub can replace a local association without changing the forge repository.
use super::{Candidate, PgPool, Signal, Uuid, decide, eligible, imported, kit, stored};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5b_reimport_cannot_read_a_prior_receipt_or_reopen_a_tombstone(pool: PgPool) {
    let kit = kit(&pool).await;
    let old = imported(&kit).await;
    let mut tx = pool.begin().await.unwrap();
    let receipt = decide(&mut tx, &old, Signal::Push).await.unwrap();
    tx.commit().await.unwrap();

    // Isolate retention from changes to identity. Discard the simulated
    // retirement so the next check exercises a live predecessor receipt.
    let mut retention = pool.begin().await.unwrap();
    sqlx::query("UPDATE decision_receipt SET receipt=NULL")
        .execute(&mut *retention)
        .await
        .unwrap();
    assert!(eligible(&mut retention, &old).await.is_some());
    assert!(decide(&mut retention, &old, Signal::Poll).await.is_none());
    retention.rollback().await.unwrap();

    // Match the first installation. The helper restores Projects after connecting.
    // A background sync must not race the explicit replacement below.
    crate::projects::set_projects(&pool, false).await;
    let account = kit.connect_installation("78").await;
    let mut next = Candidate {
        repository: Uuid::now_v7(),
        account: account.into(),
        ..old.clone()
    };
    reimport(&pool, &next).await;
    let mut tx = pool.begin().await.unwrap();
    assert!(eligible(&mut tx, &old).await.is_none());
    assert!(eligible(&mut tx, &next).await.is_some());
    // Even a repeated review ID cannot disclose a prior association's receipt.
    assert!(decide(&mut tx, &next, Signal::Poll).await.is_none());
    tx.commit().await.unwrap();
    stored(&pool, receipt, "push").await;

    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE decision_receipt SET receipt=NULL")
        .execute(&mut *tx)
        .await
        .unwrap();
    next.revision = Uuid::now_v7();
    sqlx::query("UPDATE decision_review SET revision=$1")
        .bind(next.revision)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(eligible(&mut tx, &next).await.is_some());
    for signal in [Signal::Poll, Signal::Push] {
        assert!(decide(&mut tx, &next, signal).await.is_none());
    }
    tx.commit().await.unwrap();
    let rows: Vec<Option<Uuid>> = sqlx::query_scalar("SELECT receipt FROM decision_receipt")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(rows, [None]);
}

// Model the new imported row under the same project using the second stub account.
async fn reimport(pool: &PgPool, c: &Candidate) {
    let mut tx = pool.begin().await.unwrap();
    for change in [
        "WITH prior AS (DELETE FROM projects.repositories WHERE external_id='1' RETURNING *)
         INSERT INTO projects.repositories(id,project_id,account_id,forge,external_id,full_name,
            html_url,default_branch,private,archived,fork,original,first_seen_at,updated_at)
         SELECT $1,project_id,$2,forge,external_id,full_name,html_url,default_branch,private,
            archived,fork,original,now(),now() FROM prior",
        "UPDATE decision_review SET repository=$1,account_id=$2,instance_key=a.instance_key,
            credential_id=a.credential_id FROM sources.accounts a WHERE a.id=$2",
        "UPDATE observed_head SET repository=$1,account_id=$2",
    ] {
        let result = sqlx::query(change)
            .bind(c.repository)
            .bind(c.account)
            .execute(&mut *tx)
            .await
            .unwrap();
        assert_eq!(result.rows_affected(), 1);
    }
    tx.commit().await.unwrap();
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5b_only_separately_reviewed_recipe_revisions_or_platforms_add_decisions(pool: PgPool) {
    let mut c = super::fixture(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    decide(&mut tx, &c, Signal::Poll).await.unwrap();
    for (recipe, target) in [
        (c.recipe_revision, "linux-aarch64"),
        (Uuid::now_v7(), "linux-aarch64"),
    ] {
        c.recipe_revision = recipe;
        c.target = target;
        assert!(decide(&mut tx, &c, Signal::Push).await.is_none());
        c.revision = Uuid::now_v7();
        sqlx::query("UPDATE decision_review SET revision=$1, recipe_revision=$2, target=$3")
            .bind(c.revision)
            .bind(recipe)
            .bind(target)
            .execute(&mut *tx)
            .await
            .unwrap();
        let first = decide(&mut tx, &c, Signal::Push).await.unwrap();
        assert_eq!(decide(&mut tx, &c, Signal::Poll).await, Some(first));
    }
    tx.commit().await.unwrap();
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(DISTINCT receipt) FROM decision_receipt")
            .fetch_one(&pool)
            .await
            .unwrap(),
        3
    );
}
