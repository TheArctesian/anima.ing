use std::time::Duration;

use tokio::time::Instant;
use uuid::Uuid;

use super::{Arrivals, CAPACITY};

const LIMIT: Duration = Duration::from_millis(500);
const THREAD: Uuid = Uuid::from_u128(1);
const OTHER: Uuid = Uuid::from_u128(2);

/// How long `wait` takes on the paused clock when `published` arrive while it waits.
async fn waited(published: &[Uuid]) -> Duration {
    let arrivals = Arrivals::default();
    let mut follower = arrivals.follow(THREAD);
    let started = Instant::now();
    tokio::join!(follower.wait(LIMIT), async {
        for thread in published {
            arrivals.publish(*thread);
        }
    });
    started.elapsed()
}

#[tokio::test(start_paused = true)]
async fn thr_023_a_follower_wakes_for_its_own_thread_only() {
    assert_eq!(waited(&[OTHER, THREAD]).await, Duration::ZERO);
    assert_eq!(waited(&[OTHER]).await, LIMIT);
}

#[tokio::test(start_paused = true)]
async fn thr_023_a_follower_that_missed_wake_ups_reads_again_at_once() {
    assert_eq!(waited(&vec![OTHER; CAPACITY + 1]).await, Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn thr_023_a_wake_up_before_the_read_is_spent_and_a_later_one_is_kept() {
    let arrivals = Arrivals::default();
    let mut follower = arrivals.follow(THREAD);
    let started = Instant::now();

    arrivals.publish(THREAD);
    follower.catch_up();
    follower.wait(LIMIT).await;
    assert_eq!(started.elapsed(), LIMIT);

    follower.catch_up();
    arrivals.publish(THREAD);
    follower.wait(LIMIT).await;
    assert_eq!(started.elapsed(), LIMIT);
}
