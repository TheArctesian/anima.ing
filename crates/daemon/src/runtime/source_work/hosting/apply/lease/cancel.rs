//! HOST-070, K10 Section 6.4.6: the daemon sends the cancel of the hub to the program, and drops
//! it once the program began the stop of the project; the stop `operator` keeps its meaning.
use anima_applications_wire::{Decision, Health, Reply};
use chrono::{TimeDelta, Utc};
use daemon_core::wire::{Held, StopReason, WorkState, WorkType};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::UnixStream,
};
use uuid::Uuid;

use super::{Duration, Lease, stop::running_hub};
use crate::runtime::source_work::hosting::apply::{End, replies::result_of};

async fn reply(program: &mut UnixStream, reply: &Reply) {
    let bytes = serde_json::to_vec(reply).unwrap();
    program
        .write_u32(u32::try_from(bytes.len()).unwrap())
        .await
        .unwrap();
    program.write_all(&bytes).await.unwrap();
}

async fn decision(program: &mut UnixStream) -> Decision {
    let length = program.read_u32().await.unwrap() as usize;
    let mut bytes = vec![0; length];
    program.read_exact(&mut bytes).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn item() -> Held {
    Held {
        id: Uuid::now_v7(),
        attempt: 1,
    }
}

fn lease() -> daemon_core::wire::Lease {
    daemon_core::wire::Lease {
        until: Utc::now() + TimeDelta::seconds(90),
    }
}

#[tokio::test]
async fn host_070_a_cancel_of_the_hub_reaches_the_program_and_the_item_ends_cancelled() {
    let (authority, reports, server) = running_hub(lease(), Some(StopReason::Cancel)).await;
    let held = item();
    let mut lease = Lease::new(
        (&authority, held),
        lease(),
        Duration::from_secs(60),
        WorkType::ApplicationApply,
    );
    lease.cancel.started(true);
    let (mut daemon, mut program) = UnixStream::pair().unwrap();
    let program = tokio::spawn(async move {
        assert_eq!(decision(&mut program).await, Decision::Cancel);
        reply(&mut program, &Reply::Cancelled).await;
    });
    let end = result_of(&mut daemon, &mut lease, (None, false)).await;
    program.await.unwrap();
    let Ok(end @ End::Cancelled) = end else {
        panic!("the item ends cancelled");
    };
    let report = end.report(held, 3).unwrap();
    assert_eq!(report.state, WorkState::Stopped);
    assert_eq!(report.result.unwrap().cause.as_deref(), Some("cancelled"));
    assert!(
        reports
            .lock()
            .unwrap()
            .iter()
            .all(|sent| sent.state == WorkState::Running)
    );
    server.abort();
}

#[tokio::test]
async fn host_070_after_starting_the_daemon_sends_no_cancel_and_the_apply_goes_on() {
    let (authority, reports, server) = running_hub(lease(), Some(StopReason::Cancel)).await;
    let mut lease = Lease::new(
        (&authority, item()),
        lease(),
        Duration::from_secs(60),
        WorkType::ApplicationApply,
    );
    lease.cancel.started(true);
    let (mut daemon, mut program) = UnixStream::pair().unwrap();
    reply(&mut program, &Reply::Starting).await;
    reply(&mut program, &Reply::CheckingHealth).await;
    reply(
        &mut program,
        &Reply::Applied {
            health: Health::Healthy,
        },
    )
    .await;
    let end = result_of(&mut daemon, &mut lease, (None, false)).await;
    assert!(matches!(end, Ok(End::Applied(Health::Healthy))));
    drop(daemon);
    let mut rest = Vec::new();
    program.read_to_end(&mut rest).await.unwrap();
    assert_eq!(rest.len(), 0, "no cancel after starting");
    let sent = reports.lock().unwrap();
    let start = sent
        .iter()
        .find_map(|report| report.log.as_ref())
        .expect("the step start reaches the hub");
    assert_eq!(start.text, "application_apply step=start\n");
    server.abort();
}

#[tokio::test]
async fn host_070_the_stop_of_the_operator_stays_the_stop_of_section_7() {
    let (authority, _reports, server) = running_hub(lease(), Some(StopReason::Operator)).await;
    let mut lease = Lease::new(
        (&authority, item()),
        lease(),
        Duration::from_secs(60),
        WorkType::ApplicationApply,
    );
    lease.cancel.started(false);
    let (mut daemon, _program) = UnixStream::pair().unwrap();
    let end = result_of(&mut daemon, &mut lease, (None, false)).await;
    assert!(matches!(end, Err(End::Stopped(StopReason::Operator))));
    server.abort();
}
