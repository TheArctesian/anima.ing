//! Local Hosting settings command.
use std::process::ExitCode;

#[cfg(unix)]
fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments
        .first()
        .is_some_and(|flag| flag == "--enable-user")
    {
        return enable_user(&arguments[1..]);
    }
    system(&arguments)
}

/// `--enable-user <settings-file> <socket> <docker-path> <compose-path> --user <uid>`: an engine
/// of a user (a Mac with Docker Desktop, a rootless Docker).
#[cfg(unix)]
fn enable_user(arguments: &[std::ffi::OsString]) -> ExitCode {
    use anima_applications::settings::{UserEngine, install_user_engine};
    use std::path::Path;

    let [file, socket, docker, compose, flag, uid] = arguments else {
        return usage();
    };
    let (Some(socket), Some(docker), Some(compose), Some(user)) = (
        socket.to_str(),
        docker.to_str(),
        compose.to_str(),
        uid.to_str().and_then(|uid| uid.parse::<u32>().ok()),
    ) else {
        return usage();
    };
    if flag != "--user" {
        return usage();
    }
    let engine = UserEngine {
        socket,
        docker,
        compose,
        user,
    };
    finish(install_user_engine(Path::new(file), &engine))
}

#[cfg(not(target_os = "linux"))]
fn system(_arguments: &[std::ffi::OsString]) -> ExitCode {
    usage()
}

#[cfg(target_os = "linux")]
fn system(arguments: &[std::ffi::OsString]) -> ExitCode {
    use anima_applications::settings;
    use std::path::Path;

    if let [status, root] = arguments
        && status == "--status"
    {
        return finish(settings::observe_setup(Path::new(root)).map(|observation| {
            println!("{}", serde_json::json!(observation));
        }));
    }
    if let [flag, root, application, port] = arguments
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
    if let [flag, value, root] = arguments
        && flag == "--graphics-processors"
        && (value == "on" || value == "off")
    {
        return finish(settings::set_graphics_processors(
            Path::new(root),
            value == "on",
        ));
    }
    let (arguments, accepted) = match arguments {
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
        let graphics = settings::found(Path::new("/"));
        let result =
            settings::install_system_docker(Path::new(root), (docker, compose), accepted, graphics);
        if let (Ok(()), Some(graphics)) = (&result, graphics) {
            println!("{}", graphics.line());
        }
        return finish(result);
    }
    usage()
}

#[cfg(unix)]
fn usage() -> ExitCode {
    eprintln!(
        "Usage: anima-hosting-settings --enable <application-root> <docker-path> <compose-path> [--user <uid>]\n       anima-hosting-settings --enable-user <settings-file> <socket> <docker-path> <compose-path> --user <uid>\n       anima-hosting-settings --status <application-root>\n       anima-hosting-settings --public|--not-public <application-root> <application> <port>\n       anima-hosting-settings --graphics-processors on|off <application-root>"
    );
    ExitCode::from(2)
}

#[cfg(unix)]
fn finish<E: std::fmt::Display>(result: Result<(), E>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(unix))]
fn main() -> ExitCode {
    eprintln!("Hosting setup requires Linux or a Mac.");
    ExitCode::FAILURE
}
