use super::*;

#[tokio::test]
async fn r820_retries_only_the_latest_container_sample_until_accepted_or_malformed() {
    use daemon_core::wire::{ContainerUsage, ContainerUsageBatch};

    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    let sample = |time, bytes| {
        Event::Containers(ContainerUsageBatch {
            at: at(time),
            items: vec![ContainerUsage {
                id: "a".repeat(64),
                cpu_percent: None,
                memory_bytes: bytes,
                memory_limit_bytes: None,
            }],
        })
    };
    hub.queue_push([
        Reply::json(503, "{}"),
        Reply::refuse(RefusalCode::Malformed),
    ]);
    feed(&mut rig, 1, 3);
    rig.pusher.accept(sample(20, 20));
    rig.pusher.accept(sample(30, 30));
    rig.pusher.accept(sample(30, 31));
    rig.pusher.accept(sample(20, 21));
    rig.pusher.push_due(at(40)).await;
    rig.pusher.push_due(at(60)).await;
    feed(&mut rig, 7, 1);
    rig.pusher.push_due(at(80)).await;
    feed(&mut rig, 9, 1);
    rig.pusher.accept(sample(200, 200));
    rig.pusher.accept(sample(90, 90));
    rig.pusher.push_due(at(100)).await;
    feed(&mut rig, 11, 1);
    rig.pusher.push_due(at(120)).await;

    let pushes = hub.seen("push");
    let reported: Vec<_> = pushes
        .iter()
        .map(|push| {
            push.body
                .get("containers")
                .map(|sample| sample["items"][0]["memoryBytes"].as_u64().unwrap())
        })
        .collect();
    assert_eq!(reported, [Some(30), Some(30), None, Some(90), None]);
}
