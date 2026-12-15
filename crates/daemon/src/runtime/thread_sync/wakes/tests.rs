use std::time::Duration;

use tokio::time::{Instant, sleep};

use super::*;

const TEST_PACE: Pace = Pace {
    spacing: Duration::from_secs(5),
    backstop: Duration::from_mins(1),
};

#[tokio::test(start_paused = true)]
async fn with_no_change_the_cycle_runs_at_once_and_then_at_the_backstop() {
    let mut wakes = Wakes::new(TEST_PACE);
    let began = Instant::now();
    wakes.next().await;
    assert_eq!(began.elapsed(), Duration::ZERO);
    wakes.next().await;
    assert_eq!(began.elapsed(), Duration::from_mins(1));
}

#[tokio::test(start_paused = true)]
async fn a_change_runs_the_cycle_after_the_spacing_and_not_before() {
    let mut wakes = Wakes::new(TEST_PACE);
    let began = Instant::now();
    wakes.next().await;
    wakes.changed.notify_one();
    wakes.next().await;
    assert_eq!(began.elapsed(), Duration::from_secs(5));

    let changed = wakes.changed.clone();
    tokio::spawn(async move {
        sleep(Duration::from_secs(20)).await;
        changed.notify_one();
    });
    wakes.next().await;
    assert_eq!(began.elapsed(), Duration::from_secs(25));
}

#[tokio::test(start_paused = true)]
async fn a_publication_request_runs_the_cycle_before_the_backstop() {
    let mut wakes = Wakes::new(TEST_PACE);
    let began = Instant::now();
    wakes.next().await;
    publication_requested();
    wakes.next().await;
    assert_eq!(began.elapsed(), Duration::from_secs(5));
}

#[cfg(target_os = "linux")]
mod linux {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use agent_threads::control;
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
    use tokio::net::{UnixListener, UnixStream};
    use tokio::sync::oneshot;
    use tokio::time::timeout;

    use super::*;
    use crate::config::{agent_usage::SETTINGS_FILE, private_file};

    const RANG_WITHIN: Duration = Duration::from_secs(5);
    const QUIET_FOR: Duration = Duration::from_millis(300);

    #[tokio::test]
    async fn a_change_of_a_sharing_file_rings_and_a_journal_of_a_thread_does_not() {
        let dir = tempfile::tempdir().expect("a folder");
        let home = Home::at(dir.path().to_owned());
        let changed = Arc::new(Notify::new());
        assert!(sharing_files::follow(&home, Arc::downgrade(&changed)));

        private_file::write(dir.path(), "thread-sync-device-thread.json", b"{}").expect("written");
        assert!(timeout(QUIET_FOR, changed.notified()).await.is_err());

        private_file::write(dir.path(), SETTINGS_FILE, br#"{"off":true}"#).expect("written");
        timeout(RANG_WITHIN, changed.notified())
            .await
            .expect("rang");

        std::fs::remove_file(dir.path().join(SETTINGS_FILE)).expect("removed");
        timeout(RANG_WITHIN, changed.notified())
            .await
            .expect("rang");
    }

    /// A runner of `home` that gives each connection to `serve`.
    fn runner<F>(home: &Path, serve: impl Fn(UnixStream) -> F + Send + 'static)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        let folder = home.join("threads");
        std::fs::create_dir_all(&folder).expect("a folder");
        let socket = folder.join(control::SOCKET);
        let listener = UnixListener::bind(&socket).expect("a socket");
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600)).expect("a mode");
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(serve(stream));
            }
        });
    }

    async fn watch_call(stream: &mut BufReader<UnixStream>) {
        let mut call = String::new();
        stream.read_line(&mut call).await.expect("a call");
        assert!(call.contains(r#""call":"watch""#), "{call}");
    }

    /// Holds the watch of `stream`, and says one update when `said` comes.
    async fn update_when_asked(stream: UnixStream, said: Option<oneshot::Receiver<()>>) {
        let mut stream = BufReader::new(stream);
        watch_call(&mut stream).await;
        if let Some(said) = said
            && said.await.is_ok()
        {
            let update = concat!(
                r#"{"frame":"update","thread":"00000000-0000-0000-0000-000000000001","#,
                r#""seq":1,"change":{"change":"title","title":"t"}}"#,
                "\n"
            );
            stream
                .get_mut()
                .write_all(update.as_bytes())
                .await
                .expect("said");
        }
        sleep(Duration::from_secs(3600)).await;
    }

    #[tokio::test]
    async fn each_new_watch_and_each_update_of_the_runner_ring_the_publication() {
        let dir = tempfile::tempdir().expect("a folder");
        let (say, said) = oneshot::channel::<()>();
        let said = std::sync::Mutex::new(Some(said));
        runner(dir.path(), move |stream| {
            update_when_asked(stream, said.lock().expect("a lock").take())
        });
        let changed = Arc::new(Notify::new());
        tokio::spawn(runner_watch::follow(
            Home::at(dir.path().to_owned()),
            changed.clone(),
        ));

        timeout(RANG_WITHIN, changed.notified())
            .await
            .expect("the new watch rang");
        assert!(timeout(QUIET_FOR, changed.notified()).await.is_err());
        say.send(()).expect("the runner waits");
        timeout(RANG_WITHIN, changed.notified())
            .await
            .expect("the update rang");
    }

    #[tokio::test(start_paused = true)]
    async fn thr_045_a_runner_that_closes_each_watch_is_asked_again_with_a_growing_wait() {
        let dir = tempfile::tempdir().expect("a folder");
        let watches = Arc::new(AtomicUsize::new(0));
        let counted = watches.clone();
        runner(dir.path(), move |stream| {
            let counted = counted.clone();
            async move {
                watch_call(&mut BufReader::new(stream)).await;
                counted.fetch_add(1, Ordering::SeqCst);
            }
        });
        tokio::spawn(runner_watch::follow(
            Home::at(dir.path().to_owned()),
            Arc::new(Notify::new()),
        ));

        sleep(Duration::from_mins(10)).await;
        // 2, 4, 8, 16 s and then each 30 s: about 24 watches; one each second would be 600.
        let asked = watches.load(Ordering::SeqCst);
        assert!((15..=30).contains(&asked), "{asked} watches in 10 minutes");
    }
}
