use super::{HOST, open_ports};
use serde_json::json;
use std::{
    io::{BufRead as _, BufReader, Read as _, Write as _},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub(super) struct Host {
    sequence: u64,
    child: Child,
    input: Option<ChildStdin>,
}

impl Host {
    pub(super) fn running(&mut self) -> bool {
        self.child.try_wait().is_ok_and(|status| status.is_none())
    }

    pub(super) fn start(
        sequence: u64,
        binary: &Path,
        socket: &Path,
        tunnel: (&Path, &Path),
    ) -> Result<Self, &'static str> {
        if !binary.is_file() {
            return Err("The private WayVNC bundle is missing. Reinstall Anima.");
        }
        let daemon = crate::carried::program("anima-daemon")
            .ok_or("The bundled daemon is missing. Reinstall Anima.")?;
        let mut command = Command::new(daemon);
        command
            .arg("screen-sharing-host")
            .env_clear()
            .env("PATH", "/usr/bin:/bin");
        for name in [
            "HOME",
            "XDG_CONFIG_HOME",
            "XDG_RUNTIME_DIR",
            "WAYLAND_DISPLAY",
            "HYPRLAND_INSTANCE_SIGNATURE",
        ] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "The screen-sharing supervisor could not start.")?;
        let input = child.stdin.take();
        let mut host = Self {
            sequence,
            child,
            input,
        };
        let output = host
            .child
            .stdout
            .take()
            .ok_or("The screen-sharing supervisor has no reply pipe.")?;
        let request = json!({ "program": binary, "socket": socket, "output": null });
        let line = format!("{request}\n");
        host.input
            .as_mut()
            .ok_or("The screen-sharing supervisor has no input pipe.")?
            .write_all(line.as_bytes())
            .map_err(|_| "The screen-sharing supervisor could not receive its request.")?;
        let reply = watch(output, sequence, tunnel);
        reply
            .recv_timeout(Duration::from_secs(35))
            .map_err(|_| "Screen-sharing startup timed out.")??;
        if !host.running() {
            return Err("The screen-sharing host stopped during setup.");
        }
        Ok(host)
    }
}

fn watch(
    output: std::process::ChildStdout,
    sequence: u64,
    tunnel: (&Path, &Path),
) -> mpsc::Receiver<Result<(), &'static str>> {
    let (sent, reply) = mpsc::sync_channel(1);
    let program = tunnel.0.to_path_buf();
    let folder = tunnel.1.to_path_buf();
    thread::spawn(move || {
        let mut output = BufReader::new(output);
        let mut response = String::new();
        let result = (&mut output)
            .take(512)
            .read_line(&mut response)
            .map_err(|_| "The screen-sharing supervisor did not answer.")
            .and_then(|_| outcome(&response));
        if sent.send(result).is_err() || result.is_err() {
            return;
        }
        response.clear();
        let _ended = (&mut output).take(512).read_line(&mut response);
        if let Ok(mut held) = HOST.lock()
            && held.as_ref().is_some_and(|host| host.sequence == sequence)
        {
            *held = None;
            if open_ports::ask(&program, &folder, Some((5900, false))).is_err() {
                tauri_plugin_log::log::warn!(
                    "The screen-sharing host stopped; its tunnel port could not be closed."
                );
            }
        }
    });
    reply
}

fn outcome(response: &str) -> Result<(), &'static str> {
    let message = match response {
        "ready\n" => return Ok(()),
        "error:bundle\n" => "The private WayVNC bundle is missing or unsafe. Reinstall Anima.",
        "error:session\n" => "Screen sharing needs your active Hyprland session.",
        "error:capture\n" => "This compositor does not expose a supported screen-capture protocol.",
        "error:input\n" => "This compositor does not expose virtual keyboard and pointer input.",
        "error:clipboard\n" => "This compositor does not expose clipboard control.",
        "error:port\n" => {
            "Port 5900 is already in use. Stop the other screen-sharing server first."
        }
        "error:enrolment\n" => {
            "Enroll this computer's daemon with this hub before enabling screen sharing."
        }
        "error:publication\n" => {
            "The hub could not store the screen-sharing credential. Access stays closed."
        }
        "error:busy\n" => "Another app is already preparing screen sharing.",
        _ => {
            "The private screen-sharing process could not start or authenticate. Access stays closed."
        }
    };
    Err(message)
}

impl Drop for Host {
    fn drop(&mut self) {
        self.input = None;
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if self.child.try_wait().is_ok_and(|status| status.is_some()) {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        // Its own WayVNC child also dies through PR_SET_PDEATHSIG; no PID from disk is signalled.
        if self.child.kill().is_err() {
            tauri_plugin_log::log::warn!("The screen-sharing supervisor could not be stopped.");
        }
        if self.child.wait().is_err() {
            tauri_plugin_log::log::warn!("The screen-sharing supervisor could not be reaped.");
        }
    }
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
