pub mod browser;
pub mod fake_hub;
pub mod file_access;
pub mod forge;
pub mod github;
pub mod operator;
pub mod output_shape;
pub mod real_hub;
pub mod subscription_hub;
#[cfg_attr(windows, path = "kit/terminal/windows.rs")]
pub mod terminal;
pub mod tunnel_hub;

use std::path::PathBuf;
use std::process::Stdio;

use tempfile::TempDir;
use tokio::io::AsyncWriteExt as _;
use tokio::process::Command;

#[derive(Debug)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub struct Anima {
    home: TempDir,
    variables: Vec<(String, String)>,
}

impl Anima {
    pub fn new() -> Self {
        Self {
            home: tempfile::tempdir().expect("a home folder"),
            variables: Vec::new(),
        }
    }

    pub fn with(mut self, name: &str, value: &str) -> Self {
        self.variables.push((name.to_owned(), value.to_owned()));
        self
    }

    #[cfg(unix)]
    pub fn home(&self) -> &std::path::Path {
        self.home.path()
    }

    pub fn config_dir(&self) -> PathBuf {
        #[cfg(unix)]
        {
            self.home.path().join("config").join("anima")
        }
        #[cfg(windows)]
        {
            self.home.path().join("local").join("Anima/cli")
        }
    }

    pub async fn run(&self, args: &[&str]) -> Outcome {
        self.run_with_input(args, "").await
    }

    pub fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .env_clear()
            .env("HOME", self.home.path())
            .env("XDG_CONFIG_HOME", self.home.path().join("config"))
            .env("ANIMA_TOKEN_STORE", "file")
            .envs(self.variables.iter().map(|(name, value)| (name, value)));
        #[cfg(windows)]
        {
            command.env("LOCALAPPDATA", self.home.path().join("local"));
            for name in ["SystemRoot", "WINDIR", "TEMP", "TMP", "PATH", "PATHEXT"] {
                if let Some(value) = std::env::var_os(name) {
                    command.env(name, value);
                }
            }
        }
        command
    }

    /// Standard input is a pipe, never a terminal.
    pub async fn run_with_input(&self, args: &[&str], input: &str) -> Outcome {
        self.run_program(env!("CARGO_BIN_EXE_anima"), args, input)
            .await
    }

    pub async fn run_program(&self, program: &str, args: &[&str], input: &str) -> Outcome {
        let mut command = self.command(program);
        command
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().expect("anima starts");
        let mut stdin = child.stdin.take().expect("a stdin pipe");
        stdin
            .write_all(input.as_bytes())
            .await
            .expect("input written");
        drop(stdin);
        let output = child.wait_with_output().await.expect("anima ends");
        Outcome {
            code: output.status.code().expect("an exit code, not a signal"),
            stdout: String::from_utf8(output.stdout).expect("UTF-8 output"),
            stderr: String::from_utf8(output.stderr).expect("UTF-8 errors"),
        }
    }
}

impl Outcome {
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.stdout).expect("standard output is JSON")
    }

    /// Standard error as the CMD-022 JSON error.
    pub fn error(&self) -> serde_json::Value {
        let value: serde_json::Value =
            serde_json::from_str(self.stderr.trim()).expect("standard error is JSON");
        value["error"].clone()
    }

    /// Fails, printing the whole run, unless it ended with `code`.
    pub fn exits(&self, code: i32) -> &Self {
        assert_eq!(self.code, code, "{self:?}");
        self
    }

    pub fn succeeds(&self) -> &Self {
        self.exits(0)
    }

    /// Fails, printing the whole run, unless each text is on standard output.
    pub fn prints(&self, texts: &[&str]) -> &Self {
        for text in texts {
            assert!(self.stdout.contains(text), "{text} not printed: {self:?}");
        }
        self
    }

    /// Fails, printing the whole run, unless `text` is on standard error.
    pub fn says(&self, text: &str) -> &Self {
        assert!(self.stderr.contains(text), "{text} not said: {self:?}");
        self
    }

    /// Fails when `secret` is anywhere in what the run printed (CMD-014).
    pub fn assert_never_shows(&self, secret: &str) {
        assert!(!self.stdout.contains(secret), "token on stdout: {self:?}");
        assert!(!self.stderr.contains(secret), "token on stderr: {self:?}");
    }
}
