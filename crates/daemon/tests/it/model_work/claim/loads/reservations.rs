//! Reservation and admission behavior against the scripted model router.

use anima_daemon::model::load::usable;
use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::memory::Memory;
use daemon_core::model_work::order::Parameters;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{copy_in, folders, node};

fn policy_bytes() -> u64 {
    usable(f64::from(super::RESERVATION_PERCENT) / 100.0)
        .get(&Memory::Main)
        .copied()
        .unwrap_or(0)
}

#[tokio::test]
async fn a_load_reserves_its_memory_and_a_load_with_no_room_changes_nothing() {
    let node = node().await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    copy_in(node.root.path(), a);
    copy_in(node.root.path(), b);
    let most = policy_bytes() / 10 * 6;
    assert_eq!(node.load(a, Some(most), true).await, Ok(()));
    assert_eq!(node.state(a), Some("loaded"));
    let preset = std::fs::read_to_string(
        folders(node.root.path())
            .server(node.server)
            .join("preset.ini"),
    )
    .expect("the preset");
    assert!(preset.contains(&format!("[{a}]")), "{preset}");
    let (models, memory) = node.report().await;
    assert_eq!(models[0]["state"], json!("ready"));
    assert_eq!(memory[0]["reservedBytes"], json!(most));

    // A was used just now, so it cannot be taken: B is refused and A stays as it was.
    assert_eq!(
        node.load(b, Some(most), false).await,
        Err(Cause::MemoryBusy)
    );
    assert_eq!(node.state(a), Some("loaded"));
    assert_eq!(node.state(b), None, "no load was asked");
    assert_eq!(node.report().await.0.len(), 1);
    assert_eq!(
        node.load(b, Some(policy_bytes() + 1), false).await,
        Err(Cause::MemoryShare)
    );
}

#[tokio::test]
async fn a_load_that_crashes_is_load_crash_and_holds_no_reservation() {
    let node = node().await;
    let a = Uuid::now_v7();
    copy_in(node.root.path(), a);
    node.fake.lock().expect("the fake").crash_loads = true;
    assert_eq!(node.load(a, None, false).await, Err(Cause::LoadCrash));
    let (models, memory) = node.report().await;
    assert_eq!(models, Vec::<Value>::new());
    assert_eq!(memory[0]["reservedBytes"], json!(0));
    assert!(
        node.fake.lock().expect("the fake").unloads >= 1,
        "the router is asked to unload it"
    );
}

#[tokio::test]
async fn an_unconfirmed_load_keeps_its_reservation_until_the_router_releases_it() {
    let node = node().await;
    let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
    for copy in [a, b] {
        copy_in(node.root.path(), copy);
    }
    {
        let mut fake = node.fake.lock().expect("the fake");
        fake.lose_load_reply = true;
        fake.refuse_unloads = true;
    }
    let most = policy_bytes() / 10 * 6;
    assert_eq!(
        node.load(a, Some(most), false).await,
        Err(Cause::StartFailed)
    );
    let (models, memory) = node.report().await;
    assert_eq!(
        models.first().map(|model| &model["state"]),
        Some(&json!("unloading"))
    );
    assert_eq!(memory[0]["reservedBytes"], json!(most));
    assert_eq!(
        node.load(b, Some(most), false).await,
        Err(Cause::MemoryBusy)
    );
    assert_eq!(node.state(b), None);
    {
        let mut fake = node.fake.lock().expect("the fake");
        fake.lose_load_reply = false;
        fake.refuse_unloads = false;
    }
    node.shared.tick_with(&node.routers).await;
    assert_eq!(node.state(a), Some("unloaded"));
    assert_eq!(node.load(b, Some(most), false).await, Ok(()));
}

#[tokio::test]
async fn an_unload_that_the_router_does_not_confirm_keeps_the_reservation() {
    let node = node().await;
    let a = Uuid::now_v7();
    copy_in(node.root.path(), a);
    assert_eq!(node.load(a, None, false).await, Ok(()));
    node.fake.lock().expect("the fake").refuse_unloads = true;
    let unload = Parameters::Unload {
        server: node.server,
        copy: a,
    };
    assert_eq!(
        node.shared.run_with(&unload, &node.routers).await,
        Err(Cause::StartFailed)
    );
    assert_eq!(node.report().await.0[0]["state"], json!("ready"));
    node.fake.lock().expect("the fake").refuse_unloads = false;
    assert_eq!(node.shared.run_with(&unload, &node.routers).await, Ok(()));
    assert_eq!(node.report().await.0, Vec::<Value>::new());
}
