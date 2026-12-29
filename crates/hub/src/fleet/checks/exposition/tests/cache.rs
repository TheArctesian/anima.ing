//! The ten-second exposition cache (D-24).

use std::{
    future::{Ready, ready},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use chrono::{DateTime, Utc};

use crate::fleet::checks::exposition::cache::{BUILD_LIMIT, Cache, FAILED_FOR, FRESH_FOR};

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000 + seconds, 0).unwrap()
}

fn quick(builds: &Arc<AtomicUsize>) -> impl FnOnce() -> Ready<Option<String>> + use<> {
    let builds = Arc::clone(builds);
    move || {
        let run = builds.fetch_add(1, Ordering::SeqCst) + 1;
        ready(Some(format!("build {run}")))
    }
}

fn started(builds: &AtomicUsize) -> usize {
    builds.load(Ordering::SeqCst)
}

#[tokio::test]
async fn d_24_scrapes_during_a_build_share_it() {
    let (cache, builds) = (Cache::default(), Arc::default());
    let (release, held) = tokio::sync::oneshot::channel::<()>();
    let quick_one = quick(&builds);
    let slow = move || async move {
        held.await.unwrap();
        quick_one().await
    };

    let (first, second, ()) = tokio::join!(
        cache.body(at(0), slow),
        cache.body(at(1), quick(&builds)),
        async { release.send(()).unwrap() },
    );

    assert_eq!(started(&builds), 1);
    assert_eq!(first.as_deref(), Some(&b"build 1"[..]));
    assert_eq!(second, first);
}

#[tokio::test(start_paused = true)]
async fn d_24_a_hung_build_fails_its_round_after_the_limit() {
    let (cache, builds) = (Cache::default(), Arc::default());
    let start = tokio::time::Instant::now();

    let hung = cache.body(at(0), std::future::pending).await;
    let waited = start.elapsed();
    let next = cache.body(at(0) + FAILED_FOR, quick(&builds)).await;

    assert_eq!(hung, None);
    assert!(waited >= BUILD_LIMIT, "{waited:?}");
    assert_eq!(next.as_deref(), Some(&b"build 1"[..]));
}

#[tokio::test]
async fn d_24_a_build_that_panics_fails_its_scrape_and_the_next_scrape_rebuilds() {
    let (cache, builds) = (Cache::default(), Arc::default());
    let panics = || async { panic!("the build broke") };

    let broken = cache.body(at(0), panics).await;
    let next = cache.body(at(0), quick(&builds)).await;

    assert_eq!(broken, None);
    assert_eq!(next.as_deref(), Some(&b"build 1"[..]));
}

#[tokio::test]
async fn d_24_a_clock_moved_back_ten_seconds_rebuilds() {
    let (cache, builds) = (Cache::default(), Arc::default());

    cache.body(at(100), quick(&builds)).await;
    let back = cache.body(at(100) - FRESH_FOR, quick(&builds)).await;

    assert_eq!(back.as_deref(), Some(&b"build 2"[..]));
}
