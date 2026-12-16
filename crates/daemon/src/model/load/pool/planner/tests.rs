use super::*;
fn example() -> Layout {
    Layout {
        layers: vec![2 * GIB; 12],
        host: GIB,
        output: GIB,
        declared: Some(12),
        sparse: true,
        cache: GIB,
    }
}
#[test]
fn v1_replay_layer_budgets_and_context_growth() {
    let mut layout = example();
    let plans = |ram: u64, peer: u64| layout.candidates(ram * GIB, 11 * GIB, peer * GIB);
    let fit = plans(19, 12);
    assert_eq!(fit.len(), 1);
    assert_eq!(
        (fit[0].local_layers, fit[0].peer_layers, fit[0].deficit),
        (4, 0, 0)
    );
    let narrow = plans(15, 6);
    assert_eq!(
        narrow
            .iter()
            .map(|p| (p.peer_layers, p.deficit / GIB))
            .collect::<Vec<_>>(),
        [(0, 4), (1, 2), (2, 0)]
    );
    assert_eq!(plans(15, 0), narrow[..1]);
    assert_eq!(plans(10, 0), Vec::new());
    let remote = plans(10, 12);
    assert_eq!(remote.last().unwrap().peer_layers, 5);
    assert!(
        remote
            .iter()
            .all(|p| p.peer_layers > 0 && p.remote <= 12 * GIB)
    );
    layout.cache = 2 * GIB;
    assert!(layout.plan(10 * GIB, 11 * GIB, 12 * GIB).is_none());
}

#[test]
fn v1_replay_rank_layers_by_upload_and_physical_paging() {
    use super::super::history::{Engine, Link, Local};
    use std::time::Duration;
    let plans = example().candidates(15 * GIB, 11 * GIB, 6 * GIB);
    let mut link = Link {
        rtt: Duration::from_millis(1),
        transfer: Duration::from_millis(51),
        disk: Some(GIB),
    };
    let local = Some(Local {
        engine: Engine::Paged,
        measured: None,
    });
    let count = |link: &Link| link.challenger(&plans, local).unwrap().peer_layers;
    // Slow transfer: avoid a second upload when local paging is cheap.
    assert_eq!(count(&link), 1);
    assert_eq!(link.challenger(&plans, None).unwrap().peer_layers, 2);
    link.disk = Some(GIB / 4);
    assert_eq!(count(&link), 2);
    link.disk = None;
    assert_eq!(count(&link), 2);
    link.disk = Some(GIB);
    link.transfer = Duration::from_millis(3);
    assert_eq!(count(&link), 2);
    link.transfer = link.rtt;
    assert_eq!(count(&link), 2);
    assert_eq!(plans[1].upload, 2 * GIB);
    assert_eq!(plans[1].remote, 4 * GIB);
}

#[test]
fn v1_replay_skip_uncompetitive_uploads_only_with_a_local_alternative() {
    use super::super::history::{Cost, Engine, Link, Local};
    use std::time::Duration;
    let plans = example().candidates(15 * GIB, 11 * GIB, 6 * GIB);
    let rtt = Duration::from_millis(1);
    let mut link = Link {
        rtt,
        // 4.5 ns/byte over the extra 2 * (1 MiB - 16 KiB) echoed bytes.
        transfer: rtt + Duration::from_nanos(9 * (1_048_576 - 16_384)),
        disk: Some(GIB),
    };
    let local = Some(Local {
        engine: Engine::Magnitude,
        measured: Some(Cost {
            startup: Duration::ZERO,
            request: Duration::from_nanos(10 * GIB),
            first: Some(rtt),
        }),
    });
    // Upload alone reaches 90% of the incumbent's cold total.
    assert!(link.challenger(&plans, local).is_none());
    link.transfer -= Duration::from_nanos(1);
    assert_eq!(link.challenger(&plans, local).unwrap().peer_layers, 1);
    link.transfer = Duration::from_millis(251);
    assert!(link.challenger(&plans, local).is_none());
    assert_eq!(link.challenger(&plans, None).unwrap().peer_layers, 2);
}

#[test]
fn whole_layers_use_minimal_remote_bytes_and_leave_output_local() {
    let layout = example();
    let fit = layout.plan(23 * GIB, 7 * GIB, 18 * GIB).unwrap();
    assert_eq!((fit.local_layers, fit.peer_layers, fit.remote), (2, 0, 0));
    assert!(!fit.flags(None).contains("rpc"));
    let split = layout.plan(18 * GIB, 7 * GIB, 18 * GIB).unwrap();
    assert_eq!((split.local_layers, split.peer_layers), (2, 3));
    assert_eq!(
        (split.gpu, split.remote, split.ram),
        (7 * GIB, 8 * GIB, 17 * GIB)
    );
    let flags = split.flags(Some(41234));
    assert!(flags.contains("gpu-layers = 6"));
    assert!(flags.contains("RPC0,CUDA0"));
    assert!(flags.contains("tensor-split = 5,7"));
    assert!(flags.contains("127.0.0.1:41234"));
}

#[test]
fn partial_layer_headroom_and_paging_limit() {
    let mut layout = example();
    let split = layout.plan(18 * GIB, 7 * GIB, 8 * GIB - 1).unwrap();
    assert_eq!(split.peer_layers, 2);
    assert_eq!(split.deficit, GIB);
    assert!(layout.plan(16 * GIB, 7 * GIB, 0).is_none());
    assert!(layout.plan(16 * GIB, 7 * GIB, 10 * GIB).is_some());
    assert!(layout.plan(16 * GIB, 5 * GIB - 1, 30 * GIB).is_none());
    layout.sparse = false;
    assert!(layout.plan(18 * GIB, 7 * GIB, 8 * GIB - 1).is_none());
}

#[test]
fn tensor_offsets_across_shards_are_checked() {
    let mut layout = Layout::default();
    layout
        .weights(vec![(0, "blk.0.a"), (23, "output.weight")], 40)
        .unwrap();
    layout
        .weights(vec![(0, "blk.0.b"), (30, "blk.1.a")], 90)
        .unwrap();
    assert_eq!(layout.layers, vec![53, 60]);
    assert_eq!(layout.output, 17);
    assert!(layout.weights(vec![(1, "blk.0.c")], 0).is_none());
    assert!(layout.weights(vec![(0, "blk.9999999.w")], 10).is_none());
    assert!(layout.shard(b"GGUF", 100).is_none());
}
