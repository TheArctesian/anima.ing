//! Task TH199: a bot never switches to a different login or account at a limit (THR-273, THR-276,
//! BOT-079; OD-THR135 B). The account of the copy of the hub is Limited, and a different node has a
//! free account: the trigger waits, the hub asks for the windows of the node of the copy only, the
//! copy stays the one of that node, and after the reset the run starts with that same sign-in.

use std::sync::{Arc, Mutex, PoisonError};

use anima_hub::{
    fleet::bots::{
        model::Program,
        schedule::{Node, NodeUnreadable, Nodes, Start, Window},
    },
    ids::DeviceId,
};
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::{READY, Scene, at, started, triggers, waiting_bot};
use crate::bots::{DEVICE, plant};

/// `docker-host` of the fixture `devices`: a node with a free account of Claude Code.
const OTHER: &str = "0190a000-0000-7000-8002-000000000002";
const CODEX: &str = "codex-of-pve-01-th199";
const CLAUDE: &str = "claude-of-docker-host-th199";

/// Each node is ready; the account of `DEVICE` reached a window that resets at minute 300, and
/// each other account is free. Each read of the windows is kept.
#[derive(Default)]
struct Accounts {
    read: Mutex<Vec<(DeviceId, Program)>>,
}

#[async_trait]
impl Nodes for Accounts {
    async fn node(&self, _: DeviceId, _: Start<'_>) -> Result<Node, NodeUnreadable> {
        Ok(READY)
    }

    async fn windows(
        &self,
        device: DeviceId,
        program: Program,
    ) -> Result<Vec<Window>, NodeUnreadable> {
        (self.read.lock().unwrap_or_else(PoisonError::into_inner)).push((device, program));
        let limited = device.to_string() == DEVICE;
        Ok(limited
            .then_some(Window {
                reached: true,
                resets_at: Some(at(300)),
            })
            .into_iter()
            .collect())
    }

    async fn gives_lead_tools(&self, _: DeviceId) -> Result<bool, NodeUnreadable> {
        Ok(true)
    }
}

async fn copied_from(pool: &PgPool) -> Vec<(String, Uuid)> {
    sqlx::query_as("SELECT program, device_id FROM bots.agent_accounts ORDER BY program")
        .fetch_all(pool)
        .await
        .unwrap()
}

fn holds(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|part| part == text.as_bytes())
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th199_thr_273_a_limit_waits_for_the_reset_and_never_switches_the_account(pool: PgPool) {
    let accounts = Arc::new(Accounts::default());
    let mut scene = Scene::with_nodes(&pool, Arc::clone(&accounts) as Arc<dyn Nodes>).await;
    plant(&pool, Program::Codex, DEVICE, CODEX.as_bytes()).await;
    plant(&pool, Program::ClaudeCode, OTHER, CLAUDE.as_bytes()).await;
    let bot = waiting_bot(&scene, &pool).await;
    let before = copied_from(&pool).await;

    for minute in [201, 250, 299] {
        assert_eq!(scene.round(minute).await.started, 0, "Limited at {minute}");
    }
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(shown[0]["reason"], "LIMITED", "{shown:?}");
    assert_eq!(
        copied_from(&pool).await,
        before,
        "no other sign-in was taken"
    );
    let read = accounts.read.lock().unwrap().clone();
    let device: DeviceId = DEVICE.parse().unwrap();
    assert!(read.contains(&(device, Program::Codex)), "{read:?}");
    assert!(
        read.iter().all(|asked| *asked == (device, Program::Codex)),
        "only the account of the copy was read: {read:?}"
    );

    assert_eq!(scene.round(301).await.started, 1, "the reset passed");
    let start = started(&mut scene).await;
    let bytes = start.sign_in.bytes.expose();
    assert!(holds(bytes, CODEX), "the same sign-in");
    assert!(
        !holds(bytes, CLAUDE),
        "never the account of a different node"
    );
}
