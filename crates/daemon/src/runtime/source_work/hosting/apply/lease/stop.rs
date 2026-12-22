//! The adopted Stop result crosses the hub's required finishing phase.
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use daemon_core::wire::{DaemonToken, Held, WorkState, WorkType};
use uuid::Uuid;

use super::{Authority, Duration, Lease};
use crate::hub::HubClient;

#[tokio::test]
async fn only_an_adopted_stop_transitions_to_done_without_a_health_wait() {
    use super::super::End;
    use crate::hub::answer::Answer;
    use daemon_core::wire::{AdoptedVerb, ApplicationHealth};

    let initial = daemon_core::wire::Lease {
        until: Utc::now() + TimeDelta::seconds(90),
    };
    let (authority, reports, server) = running_hub(initial, None).await;
    for (kind, action) in [
        (WorkType::ApplicationApply, None),
        (WorkType::ApplicationBack, None),
        (WorkType::AdoptedApply, Some(AdoptedVerb::Up)),
        (WorkType::AdoptedApply, Some(AdoptedVerb::Restart)),
        (WorkType::AdoptedApply, Some(AdoptedVerb::Stop)),
    ] {
        let item = Held {
            id: Uuid::now_v7(),
            attempt: 1,
        };
        let mut lease = Lease::new((&authority, item), initial, Duration::from_secs(60), kind);
        let result = applied_without_wait(&mut lease, action).await;
        if action == Some(AdoptedVerb::Stop) {
            let terminal = result.ok().and_then(|end| end.report(item, 1)).unwrap();
            assert!(matches!(
                super::reports::send(&authority.hub, &authority.token, &terminal).await,
                Answer::Accepted(_)
            ));
            let sent = reports.lock().unwrap();
            let [finishing, done] = sent.as_slice() else {
                panic!("one finishing and one done report expected");
            };
            assert_eq!(finishing.id, item.id);
            assert_eq!(finishing.state, WorkState::Finishing);
            assert!(finishing.log.is_none() && finishing.result.is_none());
            assert_eq!(done.id, item.id);
            assert_eq!(done.state, WorkState::Done);
            assert_eq!(
                done.result.as_ref().unwrap().health,
                Some(ApplicationHealth::NotWaited)
            );
        } else {
            assert!(matches!(result, Err(End::Failed("orphan"))));
            assert!(reports.lock().unwrap().is_empty());
        }
    }
    server.abort();
}

async fn applied_without_wait(
    lease: &mut Lease<'_>,
    action: Option<daemon_core::wire::AdoptedVerb>,
) -> Result<super::super::End, super::super::End> {
    use anima_applications_wire::{Health, Reply};
    use tokio::{io::AsyncWriteExt as _, net::UnixStream};

    let (mut reader, mut writer) = UnixStream::pair().unwrap();
    let bytes = serde_json::to_vec(&Reply::Applied {
        health: Health::NotWaited,
    })
    .unwrap();
    writer
        .write_u32(u32::try_from(bytes.len()).unwrap())
        .await
        .unwrap();
    writer.write_all(&bytes).await.unwrap();
    super::super::replies::result_of(&mut reader, lease, (action, false)).await
}

/// A hub that accepts each report that follows the last, and answers with `stop`.
pub(super) async fn running_hub(
    lease: daemon_core::wire::Lease,
    stop: Option<daemon_core::wire::StopReason>,
) -> (
    Authority,
    Arc<std::sync::Mutex<Vec<daemon_core::wire::WorkReport>>>,
    tokio::task::JoinHandle<()>,
) {
    use axum::{Json, Router, http::StatusCode, routing::post};
    use daemon_core::wire::{Reported, WorkReport};
    use std::sync::Mutex;
    use tokio::net::TcpListener;

    let reports = Arc::new(Mutex::new(Vec::<WorkReport>::new()));
    let recorded = reports.clone();
    let router = Router::new().route(
        "/work/v1/report",
        post(move |Json(report): Json<WorkReport>| {
            let recorded = recorded.clone();
            async move {
                let mut recorded = recorded.lock().unwrap();
                let previous = recorded
                    .last()
                    .map_or(WorkState::Running, |last| last.state);
                if !previous.may_become(report.state) {
                    return Err(StatusCode::CONFLICT);
                }
                recorded.push(report);
                Ok(Json(Reported {
                    lease,
                    stop: stop.map(|reason| daemon_core::wire::StopOrder { reason }),
                    log_end: None,
                }))
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let authority = Authority {
        hub: Arc::new(HubClient::new(origin, Duration::from_secs(1)).unwrap()),
        token: Arc::new(DaemonToken::from_random([44; 32])),
    };
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (authority, reports, server)
}
