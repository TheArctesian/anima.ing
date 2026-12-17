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

#[tokio::test(start_paused = true)]
async fn a_source_that_ends_leaves_the_cycle_on_the_spacing() {
    let mut wakes = Wakes::new(TEST_PACE);
    wakes.sources.spawn(async {});
    let began = Instant::now();
    wakes.next().await;
    wakes.next().await;
    assert_eq!(began.elapsed(), Duration::from_secs(5));
    wakes.next().await;
    assert_eq!(began.elapsed(), Duration::from_secs(10));
}

#[cfg(target_os = "linux")]
mod linux {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::Path;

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

    /// The watches that a runner holds, oldest first, as the runner keeps them (THR-045): the
    /// 17th closes the oldest.
    #[derive(Default)]
    struct Slots {
        open: Vec<(bool, oneshot::Sender<()>)>,
        daemon_watches: usize,
        person_closes: usize,
    }

    /// Holds the watch of `stream` in `slots` until the runner gives its place to a newer one.
    async fn hold_in(stream: UnixStream, slots: Arc<std::sync::Mutex<Slots>>) {
        let mut stream = BufReader::new(stream);
        let mut call = String::new();
        stream.read_line(&mut call).await.expect("a call");
        let person = !call.contains(r#""id":1,"#);
        let (close, closed) = oneshot::channel();
        {
            let mut slots = slots.lock().expect("a lock");
            if slots.open.len() >= 16 {
                let (was_person, _closed) = slots.open.remove(0);
                slots.person_closes += usize::from(was_person);
            }
            slots.daemon_watches += usize::from(!person);
            slots.open.push((person, close));
        }
        let _ = closed.await;
    }

    /// A person's watch that is asked again 2 s after the runner closes it, as the desktop does.
    async fn person_watch(socket: std::path::PathBuf) {
        loop {
            if let Ok(mut stream) = UnixStream::connect(&socket).await {
                let call = concat!(r#"{"id":2,"call":"watch"}"#, "\n");
                if stream.write_all(call.as_bytes()).await.is_ok() {
                    let mut said = Vec::new();
                    let _ = tokio::io::AsyncReadExt::read_to_end(&mut stream, &mut said).await;
                }
            }
            sleep(Duration::from_secs(2)).await;
        }
    }

    #[tokio::test(start_paused = true)]
    async fn thr_045_the_standing_watch_never_takes_the_place_of_a_person_s_watch() {
        let dir = tempfile::tempdir().expect("a folder");
        let slots = Arc::new(std::sync::Mutex::new(Slots::default()));
        let held = slots.clone();
        runner(dir.path(), move |stream| hold_in(stream, held.clone()));
        tokio::spawn(runner_watch::follow(
            Home::at(dir.path().to_owned()),
            Arc::new(Notify::new()),
        ));
        sleep(Duration::from_secs(1)).await;
        let socket = dir.path().join("threads").join(control::SOCKET);
        for _ in 0..16 {
            tokio::spawn(person_watch(socket.clone()));
        }

        sleep(Duration::from_mins(10)).await;
        let slots = slots.lock().expect("a lock");
        assert_eq!(slots.person_closes, 0, "no person's watch was closed");
        assert_eq!(
            slots.daemon_watches, 1,
            "the closed watch is not asked again"
        );
        let persons = slots.open.iter().filter(|(person, _)| *person).count();
        assert_eq!(
            (persons, slots.open.len()),
            (16, 16),
            "the persons hold each place"
        );
    }
}
