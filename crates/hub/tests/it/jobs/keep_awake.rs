//! `Device.keepAwake` through the hub's routes (K8 Section 15): the default follows the claims for
//! applications, a choice wins, and only a daemon that says its state gets a mode.

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{PVE_01, Work, claim_of};
use crate::daemon::{
    batches::cpu_batch,
    harness::{Daemons, pushing_now},
};

const READ: &str = "query($id: ID!) { device(id: $id) { keepAwake { chosen effective state } } }";
const SET: &str = "mutation($id: ID!, $mode: KeepAwakeMode) {
    setDeviceKeepAwake(deviceId: $id, mode: $mode) { chosen effective state } }";

struct Machine {
    work: Work,
    token: String,
}

impl Machine {
    async fn new(pool: &PgPool) -> Self {
        let mut work = Work::new(pool).await;
        work.daemons = Daemons::at(pool, pushing_now(pool).await).await;
        let token = work.daemons.token_for(PVE_01).await;
        Self { work, token }
    }

    /// The mode in the answer to a batch with `state`.
    async fn told(&self, state: Option<&str>) -> Value {
        self.work.daemons.clock.advance(TimeDelta::seconds(10));
        let mut batch = cpu_batch(PVE_01, self.work.now(), 1.0);
        if let Some(state) = state {
            batch["keepAwake"] = json!({ "state": state });
        }
        let (status, text) = self.work.daemons.push(&self.token, &batch).await;
        match status {
            StatusCode::NO_CONTENT => Value::Null,
            StatusCode::OK => serde_json::from_str::<Value>(&text).unwrap()["keepAwake"].clone(),
            other => panic!("{other}: {text}"),
        }
    }

    async fn claims(&self, applications: bool) {
        let mut claim = claim_of(PVE_01, &json!([]));
        if applications {
            claim["applications"] = json!("on");
            claim["types"] = json!(["application_apply"]);
            claim["kinds"] = json!(["host"]);
        }
        let (status, text) = self.work.claim(&self.token, &claim).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{text}");
    }

    async fn choose(&self, mode: Option<&str>) -> Value {
        let answer = self
            .work
            .daemons
            .operate(SET, json!({ "id": PVE_01, "mode": mode }))
            .await;
        assert!(answer["errors"].is_null(), "{answer}");
        answer["data"]["setDeviceKeepAwake"].clone()
    }

    async fn reads(&self) -> Value {
        let answer = self
            .work
            .daemons
            .operate(READ, json!({ "id": PVE_01 }))
            .await;
        assert!(answer["errors"].is_null(), "{answer}");
        answer["data"]["device"]["keepAwake"].clone()
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn a_machine_that_hosts_applications_stays_awake_on_mains_until_a_person_chooses(
    pool: PgPool,
) {
    let machine = Machine::new(&pool).await;
    let nothing = json!({ "chosen": null, "effective": "NEVER", "state": null });
    assert_eq!(machine.reads().await, nothing, "before the first batch");
    assert_eq!(machine.told(Some("off")).await, "never");

    machine.claims(true).await;
    machine.claims(false).await;
    assert_eq!(
        machine.told(Some("off")).await,
        "on_mains",
        "a claim for other work does not end the hosting"
    );
    assert_eq!(machine.told(Some("held")).await, "on_mains");
    assert_eq!(
        machine.reads().await,
        json!({ "chosen": null, "effective": "ON_MAINS", "state": "HELD" })
    );

    assert_eq!(
        machine.choose(Some("NEVER")).await,
        json!({ "chosen": "NEVER", "effective": "NEVER", "state": "HELD" })
    );
    assert_eq!(machine.told(Some("held")).await, "never");
    machine.choose(Some("ALWAYS")).await;
    assert_eq!(machine.told(Some("off")).await, "always");
    machine.choose(None).await;
    assert_eq!(machine.told(Some("held")).await, "on_mains");

    machine.work.daemons.clock.advance(TimeDelta::minutes(3));
    machine.claims(false).await;
    assert_eq!(
        machine.told(Some("held")).await,
        "never",
        "the applications switch is off now"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn a_daemon_that_does_not_take_the_setting_is_told_nothing(pool: PgPool) {
    let machine = Machine::new(&pool).await;
    machine.choose(Some("ALWAYS")).await;
    assert_eq!(machine.told(None).await, Value::Null);
    assert_eq!(machine.told(Some("a_later_state")).await, Value::Null);
    assert_eq!(machine.reads().await["state"], Value::Null);
    machine.told(Some("unsupported")).await;
    assert_eq!(machine.reads().await["state"], "UNSUPPORTED");
    machine.told(None).await;
    assert_eq!(
        machine.reads().await,
        json!({ "chosen": "ALWAYS", "effective": "ALWAYS", "state": null }),
        "an older daemon came back; the choice stays"
    );
}
