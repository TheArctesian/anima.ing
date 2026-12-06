//! Local entry point of the jobs program.
use std::process::ExitCode;

/// The options of the runtime under the system unit of the jobs: the cgroups of each job under the
/// cgroup of the unit, whose network rule they keep (PRO-064), and no journal of the session.
#[cfg(target_os = "linux")]
const UNIT_OPTIONS: [&str; 2] = ["--cgroup-manager=cgroupfs", "--events-backend=file"];

/// How often the program tries to get the image while it is missing.
#[cfg(target_os = "linux")]
const PULL_EVERY: std::time::Duration = std::time::Duration::from_secs(600);

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use std::path::Path;

    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let [command, settings, root, socket] = arguments.as_slice() else {
        return usage();
    };
    if command != "serve" {
        return usage();
    }
    let settings = match anima_jobs::settings::Settings::read(Path::new(settings)) {
        Ok(settings) => settings,
        Err(error) => return report(&error),
    };
    let podman = anima_jobs::podman::Podman::new(
        settings.podman.clone(),
        UNIT_OPTIONS.map(str::to_owned).to_vec(),
    );
    let context = anima_jobs::Context {
        settings,
        podman,
        root: root.into(),
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => return report(&error),
    };
    runtime
        .block_on(serve(context, Path::new(socket)))
        .map_or_else(|error| report(&error), |()| ExitCode::SUCCESS)
}

#[cfg(target_os = "linux")]
async fn serve(context: anima_jobs::Context, socket: &std::path::Path) -> std::io::Result<()> {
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

#[cfg(target_os = "linux")]
fn report(error: &dyn std::fmt::Display) -> ExitCode {
    eprintln!("anima-jobs: {error}");
    ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn usage() -> ExitCode {
    eprintln!("Usage: anima-jobs serve <settings> <job-root> <socket>");
    ExitCode::FAILURE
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
