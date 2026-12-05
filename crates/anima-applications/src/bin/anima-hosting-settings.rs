//! Local Hosting settings command.
use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use anima_applications::settings;
    use std::path::Path;

    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if let [status, root] = arguments.as_slice()
        && status == "--status"
    {
        return finish(settings::observe_setup(Path::new(root)).map(|observation| {
            println!("{}", serde_json::json!(observation));
        }));
    }
    if let [flag, root, application, port] = arguments.as_slice()
        && (flag == "--public" || flag == "--not-public")
    {
        let (Some(application), Some(port)) = (
            application.to_str(),
            port.to_str().and_then(|port| port.parse::<u16>().ok()),
        ) else {
            return usage();
        };
        let public = flag == "--public";
        return finish(settings::set_public(
            Path::new(root),
            (application, port),
            public,
        ));
    }
    let (arguments, accepted) = match arguments.as_slice() {
        [head @ .., flag, uid] if flag == "--user" => {
            match uid.to_str().and_then(|uid| uid.parse::<u32>().ok()) {
                Some(uid) => (head, Some(uid)),
                None => return usage(),
            }
        }
        all => (all, None),
    };
    if let [confirmation, root, docker, compose] = arguments
        && confirmation == "--enable"
        && let (Some(docker), Some(compose)) = (docker.to_str(), compose.to_str())
    {
        return finish(settings::install_system_docker(
            Path::new(root),
            (docker, compose),
            accepted,
        ));
    }
    usage()
}

#[cfg(target_os = "linux")]
fn usage() -> ExitCode {
    eprintln!(
        "Usage: anima-hosting-settings --enable <application-root> <docker-path> <compose-path> [--user <uid>]\n       anima-hosting-settings --status <application-root>\n       anima-hosting-settings --public|--not-public <application-root> <application> <port>"
    );
    ExitCode::from(2)
}

#[cfg(target_os = "linux")]
fn finish(result: Result<(), anima_applications::settings::SetupError>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("Hosting setup requires Linux.");
    ExitCode::FAILURE
}
