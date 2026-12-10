//! The control service running on a private socket and journal, with a recording probe.
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    os::unix::{fs::PermissionsExt, net::UnixStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;

pub(super) const REQUEST: &str = "cb882430-1c41-4b8c-b598-1ff4bc452a1f";

pub(super) struct Appliance {
    root: TempDir,
    pub(super) socket: PathBuf,
    pub(super) journal: PathBuf,
    program: PathBuf,
    child: Option<Child>,
}

impl Appliance {
    pub(super) fn new(slow: bool) -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let journal = root.path().join("journal");
        fs::create_dir(&journal).unwrap();
        fs::set_permissions(&journal, fs::Permissions::from_mode(0o700)).unwrap();
        let program = root.path().join("probe");
        let calls = root.path().join("calls");
        let sleep = std::env::split_paths(&std::env::var_os("PATH").unwrap())
            .map(|path| path.join("sleep"))
            .find(|path| path.is_file())
            .expect("sleep on test PATH");
        let sleep = sleep.display().to_string().replace('\'', "'\\''");
        let ending = if slow {
            format!("exec '{sleep}' 5")
        } else {
            format!("'{sleep}' 0.15\nprintf 'active\\n'")
        };
        fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf 'probe\\n' >> '{}'\n{ending}\n",
                calls.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        let socket = root.path().join("control.sock");
        Self {
            root,
            socket,
            journal,
            program,
            child: None,
        }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_anima-osd"));
        command
            .arg("--socket")
            .arg(&self.socket)
            .arg("serve")
            .arg("--systemctl")
            .arg(&self.program)
            .arg("--state-directory")
            .arg(&self.journal)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command
    }

    pub(super) fn start(&mut self) {
        let mut child = self.command().spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        // The service is ready when it accepts a connection, not when its socket file exists.
        while UnixStream::connect(&self.socket).is_err() {
            assert!(
                child.try_wait().unwrap().is_none(),
                "service exited before listening"
            );
            assert!(Instant::now() < deadline, "service did not listen");
            thread::sleep(Duration::from_millis(10));
        }
        self.child = Some(child);
    }

    pub(super) fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            child.kill().unwrap();
            child.wait().unwrap();
            fs::remove_file(&self.socket).unwrap();
        }
    }

    pub(super) fn stream(&self, request: &Value) -> UnixStream {
        let mut stream = UnixStream::connect(&self.socket).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(4)))
            .unwrap();
        writeln!(stream, "{request}").unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        stream
    }

    pub(super) fn request(&self, request: &Value) -> Value {
        let mut stream = self.stream(request);
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    pub(super) fn get(&self) -> Value {
        self.request(&json!({"version":2,"operation":"operation_get","request_id":REQUEST}))
    }

    pub(super) fn wait_state(&self, state: &str) -> Value {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let reply = self.get();
            if reply["value"]["state"] == state {
                return reply["value"].clone();
            }
            assert!(Instant::now() < deadline, "expected {state}, got {reply}");
            thread::sleep(Duration::from_millis(10));
        }
    }

    pub(super) fn wait_probes(&self) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while self.probe_count() < 2 {
            assert!(Instant::now() < deadline, "probes did not start");
            thread::sleep(Duration::from_millis(10));
        }
    }

    pub(super) fn probe_count(&self) -> usize {
        fs::read_to_string(self.root.path().join("calls"))
            .unwrap_or_default()
            .lines()
            .count()
    }
}

impl Drop for Appliance {
    fn drop(&mut self) {
        self.stop();
    }
}
