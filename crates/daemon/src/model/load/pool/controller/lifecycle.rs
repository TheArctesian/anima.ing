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
                draft_head: false,
                voice: false,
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
        challenge: None,
    };
    assert!(!choice.competes());
    pool.offline.defer(id, now);
    assert!(pool.offline.waiting(id, now + Duration::from_secs(30)));
    assert!(!pool.retry.waiting(id, now));
    assert!(!pool.offline.waiting(Uuid::from_u128(2), now));
    assert!(!pool.offline.waiting(id, now + Duration::from_mins(10)));
}

fn fixture() -> (Snapshot, Plan, Cost) {
    let key = Snapshot {
        server: Uuid::nil(),
        copy: Uuid::from_u128(1),
        share: 60,
        ram: 1,
        gpu: 1,
    };
    let plan = Plan {
        ram: 1,
        gpu: 1,
        remote: 0,
        upload: 0,
        local_layers: 1,
        peer_layers: 0,
        deficit: 1,
    };
    let cost = Cost {
        startup: Duration::from_secs(1),
        request: Duration::from_secs(1),
        first: Some(Duration::from_millis(250)),
    };
    (key, plan, cost)
}

#[test]
fn v1_replay_only_a_confirmed_exclusion_makes_the_peer_sole_candidate() {
    let (key, plan, cost) = fixture();
    let now = Instant::now();
    let mut pool = Placements::default();
    let before = pool.choose(key, (None, true), now);
    assert!(!wins(before.local, cost));
    pool.history.remember((key, Engine::Magnitude), cost, now);
    pool.history.exclude_worker(key, now);
    let after = pool.choose(key, (None, true), now);
    assert!(after.local.is_none() && after.consider_peer());
    assert!(wins(after.local, cost));
    let fallback = pool.choose(key, (Some(plan), true), now);
    assert_eq!(fallback.local.unwrap().engine, Engine::Paged);
    assert!(!wins(fallback.local, cost));
    let later = pool.choose(key, (None, true), now + Duration::from_mins(10));
    assert!(!wins(later.local, cost));
    let changed = Snapshot {
        copy: Uuid::from_u128(2),
        ..key
    };
    assert!(pool.choose(changed, (None, true), now).magnitude);
}

#[test]
fn v1_replay_an_available_peer_never_starves_the_unmeasured_local_engine() {
    let (key, plan, cost) = fixture();
    let now = Instant::now();
    let both = (Some(plan), true);
    for (first, second) in [
        (Engine::Magnitude, Engine::Paged),
        (Engine::Paged, Engine::Magnitude),
    ] {
        let mut pool = Placements::default();
        let initial = pool.choose(key, both, now);
        assert!(initial.competes() && !initial.consider_peer());
        assert_eq!(initial.local.unwrap().engine, Engine::Magnitude);
        pool.history.remember((key, first), cost, now);
        let next = pool.choose(key, both, now);
        assert_eq!(next.challenge, Some(second));
        assert_eq!(next.local.unwrap().engine, first);
        assert!(!next.consider_peer());
        pool.history.remember((key, second), cost, now);
        let peer = pool.choose(key, both, now);
        assert!(peer.consider_peer() && peer.challenge.is_none());
        assert_eq!(peer.local.unwrap().engine, Engine::Magnitude);
        assert!(!wins(peer.local, cost));
    }
}
