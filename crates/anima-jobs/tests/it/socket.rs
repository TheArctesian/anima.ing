//! The socket of the jobs program: a job needs a `ready` of its own that was ready
//! (R-NEW-jobspublic).

use std::{path::PathBuf, sync::Arc};

use anima_jobs::{Context, frame, podman::Podman, server, settings::Settings};
use daemon_core::work::{
    container::{Image, JobLimits, MachineLimits},
    socket::{Ask, Job, Steps, Told},
};
use tokio::{io::BufReader, net::UnixStream};
use uuid::Uuid;

/// Asks once on a new connection and gives the first answer.
async fn ask(socket: &std::path::Path, ask: &Ask) -> Option<Told> {
    let stream = UnixStream::connect(socket).await.expect("the socket");
    let (reader, mut writer) = stream.into_split();
    frame::write(&mut writer, ask).await.expect("the ask");
    frame::read(&mut BufReader::new(reader)).await.ok()?
}

fn job() -> Job {
    Job {
        id: Uuid::nil(),
        attempt: 1,
        steps: Steps::Runner {
            version: "2.330.0".to_owned(),
            sha256: "0".repeat(64),
        },
        limits: JobLimits {
            seconds: 60,
            idle_seconds: 60,
            memory_bytes: 256 << 20,
            disk_bytes: 1 << 30,
            processes: 64,
        },
        secrets: Vec::new(),
    }
}

#[tokio::test]
async fn r_jobspublic_a_job_with_no_ready_of_its_own_gets_no_isolation() {
    let root = tempfile::tempdir().expect("a folder");
    let context = Context {
        settings: Settings {
            daemon_uid: rustix::process::getuid().as_raw(),
            image: Image::try_from(format!("a/b@sha256:{}", "0".repeat(64))).expect("an image"),
            podman: PathBuf::from("/nonexistent/podman"),
            limits: MachineLimits::default(),
            hub: Vec::new(),
        },
        podman: Podman::new(PathBuf::from("/nonexistent/podman"), Vec::new()),
        root: root.path().to_path_buf(),
        request: root.path().join("deny"),
        cgroup: PathBuf::from("/sys/fs/cgroup"),
    };
    let socket = root.path().join("jobs.sock");
    let listener = server::bind(&socket).expect("the socket");
    tokio::spawn(server::serve(Arc::new(context), listener));
    let prepare = Ask::Prepare {
        job: Box::new(job()),
    };
    assert_eq!(ask(&socket, &prepare).await, Some(Told::NoIsolation));
    let ready = ask(&socket, &Ask::Ready { hub: Vec::new() }).await;
    assert!(
        matches!(ready, Some(Told::Ready { ready: false, .. })),
        "no runtime, so not ready: {ready:?}"
    );
    assert_eq!(ask(&socket, &prepare).await, Some(Told::NoIsolation));
}
