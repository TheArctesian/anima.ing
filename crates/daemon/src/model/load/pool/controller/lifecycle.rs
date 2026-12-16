//! Both lifecycle transitions must release the placement that owns the relay.
use super::*;
use daemon_core::model_work::{
    folders::Folders,
    memory::{Held, keep::Keep},
    settings::ServerSettings,
};

fn held(copy: Uuid) -> Held {
    Held {
        copy,
        state: OnServer::Ready,
        reserved: 1,
        parts: vec![(Memory::Main, 1)],
        keep: Keep::default(),
        used_at: 0,
        returned_unused: false,
    }
}

#[test]
fn stopping_or_replacing_a_router_releases_its_placement_and_capability() {
    let root = tempfile::tempdir().unwrap();
    let folders = Folders {
        state: root.path().to_owned(),
        runtimes: root.path().join("bin"),
        models: root.path().join("models"),
    };
    let mut loads = Loads::open(folders);
    let server = Uuid::now_v7();
    let copy = Uuid::now_v7();
    for restart in [false, true] {
        loads.pool_release(server, super::super::RELEASE);
        loads.copies.insert(
            copy,
            OnNode {
                held: held(copy),
                server,
                model: root.path().join("trial.gguf"),
                projector: None,
                settings: ServerSettings::default(),
                decodes: 0,
                fit: None,
            },
        );
        loads.pool.current = Some(Placement {
            measured_tps: None,
            copy,
            plan: Plan {
                ram: 1,
                gpu: 1,
                remote: 0,
                upload: 0,
                local_layers: 1,
                peer_layers: 0,
                deficit: 0,
            },
            session: None,
        });
        assert_eq!(loads.pool.layers(copy), Some((1, 0, None)));
        if restart {
            loads.server_started(server, 0);
        } else {
            loads.server_stopped(server);
        }
        assert!(!loads.pool.tracks(copy));
        assert_eq!(loads.pool.layers(copy), None);
        assert!(!loads.pool.releases.contains(&server));
        assert!(loads.copies.is_empty());
    }
}

#[test]
fn v1_replay_offline_peer_does_not_trigger_worker_benchmarks() {
    let now = Instant::now();
    let id = Uuid::from_u128(1);
    let mut pool = Placements::default();
    let choice = Choice {
        key: Snapshot {
            server: id,
            copy: id,
            share: 60,
            ram: 1,
            gpu: 1,
        },
        local: None,
        magnitude: true,
        paged: None,
        remote: None,
    };
    assert!(!choice.competes());
    pool.offline.defer(id, now);
    assert!(pool.offline.waiting(id, now + Duration::from_secs(30)));
    assert!(!pool.retry.waiting(id, now));
    assert!(!pool.offline.waiting(Uuid::from_u128(2), now));
    assert!(!pool.offline.waiting(id, now + Duration::from_mins(10)));
}
