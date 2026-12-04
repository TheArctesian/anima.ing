//! TH85 uses a completed, matching provider snapshot after the runner restarts.

use agent_threads::drive::Usage;

use super::{Action, FIRST, Outcome, Uuid, call, ended, kit, parent, request, send};

async fn usage_of(calls: &mut super::Client, id: Uuid) -> Usage {
    let Outcome::Threads { threads, .. } = call(calls, Action::List).await else {
        panic!("list the real runner rows");
    };
    threads
        .into_iter()
        .find(|row| row.id == id)
        .and_then(|row| row.usage)
        .expect("the reported usage")
}

#[tokio::test]
async fn th85_a_fork_and_a_mismatched_session_cannot_contribute_token_totals() {
    let mut kit = kit();
    let folder = kit.path("work");
    let wrong_session = folder.join("wrong-usage-session");
    std::fs::write(folder.join("usage-fixture"), "").expect("emit fixture usage");
    std::fs::write(&wrong_session, "").expect("send foreign provider usage");
    let mut calls = kit.client().await;
    let mut watch = kit.client().await;
    let parent = parent(&kit, &mut calls, &mut watch).await;
    assert!(!usage_of(&mut calls, parent).await.session_total);

    std::fs::remove_file(&wrong_session).expect("use actual provider session");
    assert_eq!(
        call(&mut calls, send(parent, "matching provider usage")).await,
        Outcome::Ok
    );
    ended(&mut watch, parent, "parent-turn-3").await;
    let root = usage_of(&mut calls, parent).await;
    assert!(root.session_total);
    assert_eq!((root.input, root.output, root.cost_usd), (300, 12, None));

    std::fs::write(&wrong_session, "").expect("send a later foreign snapshot");
    assert_eq!(
        call(&mut calls, send(parent, "later unmatched provider usage")).await,
        Outcome::Ok
    );
    ended(&mut watch, parent, "parent-turn-4").await;
    assert_eq!(usage_of(&mut calls, parent).await, root);
    std::fs::remove_file(wrong_session).expect("use actual child session");

    std::fs::write(folder.join("release-goal"), "").expect("allow null goal receipt");
    let Outcome::Started { thread: child, .. } = call(&mut calls, request(parent, FIRST)).await
    else {
        panic!("start verified side chat");
    };
    assert_eq!(
        call(&mut calls, send(child, "explicit child message")).await,
        Outcome::Ok
    );
    ended(&mut watch, child, "child-turn-1").await;
    let fork = usage_of(&mut calls, child).await;
    assert_eq!(fork.input, 9000);
    assert!(
        !fork.session_total,
        "a fork's cumulative usage has no proven baseline"
    );

    kit.end_runner();
    kit.start();
    let mut reopened = kit.client().await;
    assert_eq!(usage_of(&mut reopened, parent).await, root);
    assert_eq!(usage_of(&mut reopened, child).await, fork);
}
