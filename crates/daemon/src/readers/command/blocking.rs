//! One blocking job for a whole reading of files, with a limit (MET-014, MET-032).
//!
//! `/proc` and `/sys` answer from memory, so a reading of them is one job on one thread, not a
//! hand-off to the blocking pool for each file. A file that never answers (a sysfs file of a
//! broken battery) must not stop the 2-second sampling, and a thread that sleeps in the kernel
//! cannot be stopped. So a job that is late is left to end by itself, its values are unknown,
//! and no new job starts until it has ended.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Marks that a job of one reading runs; one static for each kind of reading.
pub(in crate::readers) type Busy = AtomicBool;

struct Ends(&'static Busy);

impl Drop for Ends {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// The job's values, or `T::default()` (all unknown) when the job is late, panics, or the
/// earlier job of the same `busy` has not ended.
pub(in crate::readers) async fn within<T: Default + Send + 'static>(
    busy: &'static Busy,
    limit: Duration,
    job: impl FnOnce() -> T + Send + 'static,
) -> T {
    if busy.swap(true, Ordering::AcqRel) {
        return unknown("an earlier reading has not ended");
    }
    let ends = Ends(busy);
    let task = tokio::task::spawn_blocking(move || {
        let _ends = ends;
        job()
    });
    match tokio::time::timeout(limit, task).await {
        Ok(Ok(values)) => values,
        Ok(Err(_)) => unknown("the job failed"),
        Err(_) => unknown("the job was late"),
    }
}

fn unknown<T: Default>(why: &str) -> T {
    tracing::debug!(why, "a reading of files gave no values");
    T::default()
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    // Only the hung job needs a short deadline. Allow for a busy CI blocking pool.
    const LIMIT: Duration = Duration::from_secs(10);

    #[tokio::test]
    async fn met_014_a_job_in_time_gives_its_values_and_frees_its_slot() {
        static BUSY: Busy = AtomicBool::new(false);
        assert_eq!(within(&BUSY, LIMIT, || 7_u32).await, 7);
        assert_eq!(within(&BUSY, LIMIT, || 8_u32).await, 8);
    }

    #[tokio::test]
    async fn met_014_a_hung_job_is_late_and_no_second_job_starts_until_it_ends() {
        static BUSY: Busy = AtomicBool::new(false);
        let (release, wait) = mpsc::channel::<()>();
        let started = std::time::Instant::now();
        let late = within(&BUSY, Duration::from_millis(50), move || {
            let _ = wait.recv();
            5_u32
        })
        .await;
        assert_eq!(late, 0, "the values of a late reading are unknown");
        assert!(started.elapsed() < Duration::from_secs(5));

        let ran = std::sync::Arc::new(AtomicBool::new(false));
        let flag = ran.clone();
        let skipped = within(&BUSY, LIMIT, move || {
            flag.store(true, Ordering::SeqCst);
            9_u32
        })
        .await;
        assert_eq!(skipped, 0);
        assert!(
            !ran.load(Ordering::SeqCst),
            "no job runs beside the hung one"
        );

        release.send(()).expect("the hung job still waits");
        tokio::time::timeout(LIMIT, async {
            while BUSY.load(Ordering::Acquire) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the released job should free its slot");
        assert_eq!(within(&BUSY, LIMIT, || 9_u32).await, 9);
    }

    #[tokio::test]
    async fn met_014_a_job_that_panics_gives_unknown_values_and_frees_its_slot() {
        static BUSY: Busy = AtomicBool::new(false);
        let (started, mut ran) = tokio::sync::oneshot::channel();
        let lost = within(&BUSY, LIMIT, move || -> u32 {
            started.send(()).unwrap();
            panic!("a reader bug")
        })
        .await;
        ran.try_recv().expect("the panicking worker ran");
        assert!(!BUSY.load(Ordering::Acquire));
        assert_eq!(lost, 0);
        assert_eq!(within(&BUSY, LIMIT, || 3_u32).await, 3);
    }
}
