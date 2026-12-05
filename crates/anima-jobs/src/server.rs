//! The socket of the jobs program. It takes the connections of the user of the daemon only, and
//! runs one attempt at a time: one connection for each attempt, which ends the attempt when it ends.

use std::{
    fs, io,
    os::unix::fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _},
    path::Path,
    sync::Arc,
    time::Duration,
};

use daemon_core::work::socket::{Ask, Ending, Job, Told};
use tokio::{
    io::{AsyncBufRead, BufReader},
    net::{
        UnixListener, UnixStream,
        unix::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::{Mutex, mpsc, watch},
};

use crate::{Context, attempt, frame, network, sweep::sweep, unit::cgroup};

/// The lines of output that wait for the daemon; more are lost.
const WAITING_LINES: usize = 1024;

/// The longest wait for room for a message that is not a line of output.
const TELL_WAIT: Duration = Duration::from_secs(10);

/// The wait after a failed accept.
const ACCEPT_WAIT: Duration = Duration::from_secs(1);

/// The longest time from `prepared` to `run`, and of the last messages to the daemon.
const SECRETS_WAIT: Duration = Duration::from_secs(120);

/// Binds the socket. Each user may connect, so that the daemon needs no group of the jobs; the
/// program then drops each connection of a different user.
///
/// # Errors
/// When the socket cannot be made.
pub fn bind(path: &Path) -> io::Result<UnixListener> {
    let owner = rustix::process::geteuid().as_raw();
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_socket() && metadata.uid() == owner => {
            fs::remove_file(path)?;
        }
        Ok(_) => return Err(io::ErrorKind::PermissionDenied.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o666))?;
    Ok(listener)
}

/// Takes connections for as long as the program runs. A failed accept, as at the limit of open
/// files, waits and tries again, so that it does not end a job that runs.
///
/// # Errors
/// None at this time; the type keeps the place of a fault of the listener.
pub async fn serve(context: Arc<Context>, listener: UnixListener) -> io::Result<()> {
    let one = Arc::new(Mutex::new(()));
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            tokio::time::sleep(ACCEPT_WAIT).await;
            continue;
        };
        let daemon = stream
            .peer_cred()
            .is_ok_and(|peer| peer.uid() == context.settings.daemon_uid);
        if daemon {
            tokio::spawn(connection(stream, Arc::clone(&context), Arc::clone(&one)));
        }
    }
}

async fn connection(stream: UnixStream, context: Arc<Context>, one: Arc<Mutex<()>>) {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    while let Ok(Some(ask)) = frame::read::<Ask>(&mut reader).await {
        let told = match ask {
            Ask::Ready { hub } => match one.try_lock() {
                Ok(_held) => ready(&context, &hub).await,
                Err(_) => Told::Ready {
                    ready: false,
                    clean: true,
                },
            },
            Ask::Prepare { job } => {
                if let Ok(_held) = one.try_lock() {
                    held(&context, &job, reader, writer).await;
                } else {
                    let _ = frame::write(&mut writer, &Told::NoIsolation).await;
                }
                return;
            }
            Ask::Secret { .. } | Ask::Run | Ask::Stop => return,
        };
        if frame::write(&mut writer, &told).await.is_err() {
            return;
        }
    }
}

/// The program is ready when no job is left, the image is there, the limits of a container can
/// hold, and the network rule denies each current address of the computer, its router and the hub
/// (R-NEW-jobspublic).
async fn ready(context: &Context, hub: &[std::net::IpAddr]) -> Told {
    let clean = sweep(context).await;
    let image = context
        .podman
        .has_image(context.settings.image.as_str())
        .await;
    let ready = clean
        && image
        && cgroup::holds(&context.cgroup)
        && network::holds(&context.request, hub).await;
    Told::Ready { ready, clean }
}

/// One attempt: its folder, its secrets, its run and its clean-up. The end of the connection
/// stops it. The messages go out through their own task, so that a daemon that does not read can
/// hold back no limit.
async fn held(
    context: &Context,
    job: &Job,
    mut reader: BufReader<OwnedReadHalf>,
    mut writer: OwnedWriteHalf,
) {
    let Some(mut attempt) = attempt::prepare(context, job) else {
        let _ = frame::write(&mut writer, &Told::NoIsolation).await;
        return;
    };
    let (outgoing, mut queue) = mpsc::channel::<Told>(WAITING_LINES);
    let sending = tokio::spawn(async move {
        while let Some(told) = queue.recv().await {
            if frame::write(&mut writer, &told).await.is_err() {
                break;
            }
        }
    });
    let mut ending = Ending::Stopped;
    let given = outgoing.send(Told::Prepared).await.is_ok()
        && tokio::time::timeout(SECRETS_WAIT, secrets(&attempt, &mut reader))
            .await
            .unwrap_or(false);
    if given {
        let (stop, mut stopped) = watch::channel(false);
        tokio::spawn(async move {
            let _ = frame::read::<Ask>(&mut reader).await;
            let _ = stop.send(true);
        });
        ending = attempt.run(context, &mut stopped, &outgoing).await;
        let _ = outgoing.send_timeout(Told::Exited, TELL_WAIT).await;
    }
    let cleaned = attempt.clean(context).await;
    let _ = outgoing
        .send_timeout(Told::Ended { ending, cleaned }, TELL_WAIT)
        .await;
    drop(outgoing);
    let _ = tokio::time::timeout(SECRETS_WAIT, sending).await;
}

/// Takes each secret of the job until `run`; false at a stop, at the end of the connection, or at
/// a secret that the job does not need.
async fn secrets(attempt: &attempt::Attempt, reader: &mut (impl AsyncBufRead + Unpin)) -> bool {
    loop {
        match frame::read::<Ask>(reader).await {
            Ok(Some(Ask::Secret { purpose, bytes })) if attempt.needs(purpose) => {
                let Ok(value) = frame::read_value(reader, bytes).await else {
                    return false;
                };
                if attempt.secret(purpose, &value).is_err() {
                    return false;
                }
            }
            Ok(Some(Ask::Run)) => return true,
            _ => return false,
        }
    }
}
