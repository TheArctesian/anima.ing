//! A separate cadence for read-only Docker cgroup usage on a Linux host (R-820).

use std::{path::Path, time::Duration};

use chrono::Utc;
use tokio::{
    sync::mpsc,
    time::{MissedTickBehavior, interval},
};

use crate::{push::Event, readers::container_usage::Sampler};

pub(in crate::runtime) async fn sample(events: mpsc::Sender<Event>) {
    let uid = rustix::process::geteuid().as_raw();
    let mut sampler = Sampler::default();
    let mut ticks = interval(Duration::from_secs(30));
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        ticks.tick().await;
        let Ok((next, sample)) = tokio::task::spawn_blocking(move || {
            let sample = sampler.read(Path::new("/"), uid, (Utc::now(), std::time::Instant::now()));
            (sampler, sample)
        })
        .await
        else {
            return;
        };
        sampler = next;
        if let Some(sample) = sample
            && events.send(Event::Containers(sample)).await.is_err()
        {
            return;
        }
    }
}
