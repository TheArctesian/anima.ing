//! Local entry point of the jobs program: `serve` as the user of the jobs, and the three steps that
//! root runs for its unit, `setup`, `disk` and `deny`.
use std::process::ExitCode;

/// The options of the runtime under the system unit of the jobs: the cgroups of each job under the
/// cgroup of the unit, whose network rule they keep (PRO-064), and no journal of the session.
#[cfg(target_os = "linux")]
const UNIT_OPTIONS: [&str; 2] = ["--cgroup-manager=cgroupfs", "--events-backend=file"];

/// How often the program tries to get the image while it is missing.
#[cfg(target_os = "linux")]
const PULL_EVERY: std::time::Duration = std::time::Duration::from_secs(600);

/// The file of the request of the network rule, beside the socket.
#[cfg(target_os = "linux")]
const REQUEST: &str = "deny";

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::path::Path;

    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["serve", settings, root, socket] => serve(Path::new(settings), root, Path::new(socket)),
        ["deny", settings, request] => deny(Path::new(settings), Path::new(request)),
        ["disk", settings] => disk(Path::new(settings)),
        ["setup", daemon_uid, hub @ ..] => setup(daemon_uid, hub),
        _ => Err(USAGE.to_owned()),
    };
    done.map_or_else(
        |error| {
            eprintln!("anima-jobs: {error}");
            ExitCode::FAILURE
        },
        |()| ExitCode::SUCCESS,
    )
}

#[cfg(target_os = "linux")]
const USAGE: &str = "usage: anima-jobs serve <settings> <job-root> <socket> | deny <settings> <request> | disk <settings> | setup <daemon-uid> [<hub-address>...]";

#[cfg(target_os = "linux")]
fn settings(path: &std::path::Path) -> Result<anima_jobs::settings::Settings, String> {
    anima_jobs::settings::Settings::read(path).map_err(|error| error.to_string())
}

/// Runs the jobs, as the user of the jobs in its unit.
#[cfg(target_os = "linux")]
fn serve(
    settings_path: &std::path::Path,
    root: &str,
    socket: &std::path::Path,
) -> Result<(), String> {
    let settings = settings(settings_path)?;
    // Before the first thread: a cgroup moves each thread of a process only at this point.
    let cgroup =
        anima_jobs::unit::cgroup::enter().map_err(|error| format!("the cgroup: {error}"))?;
    let podman = anima_jobs::podman::Podman::new(
        settings.podman.clone(),
        UNIT_OPTIONS.map(str::to_owned).to_vec(),
    );
    let context = anima_jobs::Context {
        settings,
        podman,
        root: root.into(),
        request: socket.with_file_name(REQUEST),
        cgroup,
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime
        .block_on(listen(context, socket))
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "linux")]
async fn listen(context: anima_jobs::Context, socket: &std::path::Path) -> std::io::Result<()> {
    use std::sync::Arc;

    if !anima_jobs::sweep::sweep(&context).await {
        eprintln!("anima-jobs: a container or a folder of an earlier job is left");
    }
    let listener = anima_jobs::server::bind(socket)?;
    let context = Arc::new(context);
    tokio::spawn(image(Arc::clone(&context)));
    anima_jobs::server::serve(context, listener).await
}

/// Gets the image of the settings when it is missing, by its digest.
#[cfg(target_os = "linux")]
async fn image(context: std::sync::Arc<anima_jobs::Context>) {
    let image = context.settings.image.as_str();
    loop {
        if !context.podman.has_image(image).await && !context.podman.pull(image).await {
            eprintln!("anima-jobs: the image of the jobs cannot be pulled now");
        }
        tokio::time::sleep(PULL_EVERY).await;
    }
}

/// The root step of the network rule (R-748).
#[cfg(target_os = "linux")]
fn deny(settings_path: &std::path::Path, request: &std::path::Path) -> Result<(), String> {
    let settings = settings(settings_path)?;
    anima_jobs::network::deny::set(&settings.hub, request).map_err(|error| error.to_string())
}

/// The root step that makes the file system of the job folders.
#[cfg(target_os = "linux")]
fn disk(settings_path: &std::path::Path) -> Result<(), String> {
    let settings = settings(settings_path)?;
    anima_jobs::unit::disk::make(settings.limits.disk_bytes).map_err(|error| error.to_string())
}

/// The root step of `jobs on` that writes the settings and the units.
#[cfg(target_os = "linux")]
fn setup(daemon_uid: &str, hub: &[&str]) -> Result<(), String> {
    let daemon_uid: u32 = daemon_uid.parse().map_err(|_| USAGE.to_owned())?;
    let hub = hub
        .iter()
        .map(|address| address.parse())
        .collect::<Result<Vec<std::net::IpAddr>, _>>()
        .map_err(|_| USAGE.to_owned())?;
    let files = anima_jobs::unit::setup::files(daemon_uid, &hub);
    anima_jobs::unit::setup::write(std::path::Path::new("/"), &files)
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "macos")]
fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    anima_jobs::native::program::main(&arguments)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn main() -> ExitCode {
    eprintln!("anima-jobs: jobs run on Linux and on a Mac in this version.");
    ExitCode::FAILURE
}
