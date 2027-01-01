//! A bot on any device that names an account stays on the hub, which holds the account (THR-342).

use std::sync::Arc;

use anima_hub::{
    clock::FixedClock,
    fleet::bots::{
        runner::channel::Link,
        runs::{Forge, Running, Starter},
    },
};
use anima_runner_channel::admission::Need;
use serde_json::json;
use sqlx::PgPool;

use super::{NoLeads, Node, confirm, tick};
use crate::{
    bots::{
        add_account, input, make_query,
        runs::{READY, Scene},
        schedule::Facts,
    },
    daemon::harness::{Daemons, pushing_now},
    hub::{start, test_vault},
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn thr_342_a_bot_that_names_an_account_never_runs_with_the_sign_in_of_a_node(pool: PgPool) {
    let hub = Daemons::served(&pool, pushing_now(&pool).await).await;
    let mut scene = Scene::new(&pool).await;
    // No runner has a channel, so only the computer can take a run.
    scene.starter = Starter::new(Running {
        arrivals: anima_hub::fleet::agent_threads::Arrivals::default(),
        pool: pool.clone(),
        bus: scene.bots.hub.bus.clone(),
        link: Link::new(Need::PLACEHOLDER),
        vault: test_vault(),
        forge: Arc::clone(&scene.github) as Arc<dyn Forge>,
        nodes: Arc::new(Facts(READY, Vec::new())),
        leads: Arc::new(NoLeads),
        clock: Arc::new(FixedClock(start())),
        random: || Some([9; 16]),
    });
    let _node = Node::on(hub).await;
    let work = add_account(&pool, "Work", b"{}").await;
    let mut bots = Vec::new();
    for (name, account) in [("named", json!(work)), ("free", json!(null))] {
        let mut value = input(name, "Read the logs.");
        value["anyDevice"] = json!(true);
        value["account"] = account;
        value["schedule"] = json!({ "everyHours": 1, "timeZone": "UTC" });
        let asked = json!({ "input": value });
        let made = scene.bots.post(&make_query(), asked).await;
        let bot = made["data"]["makeBot"]["id"].clone();
        confirm(&scene.bots, bot.as_str().expect("a bot")).await;
        bots.push(bot);
    }
    tick(&scene, &pool, 200).await;
    assert_eq!(scene.round(201).await.started, 1);
    let [named, free] = bots.as_slice() else {
        panic!("two bots")
    };
    assert!(scene.active_run(named.as_str().unwrap()).await.is_null());
    assert!(scene.active_run(free.as_str().unwrap()).await.is_string());
}
