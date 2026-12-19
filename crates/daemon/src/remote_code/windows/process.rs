//! The provider gets only the interactive user's environment and a supervised pipe.
use agent_threads::drive::{
    Answer, ClaudeDecoder, ClaudeInput, CodexDecoder, CodexInput, CodexPlace, DriveEvent, Launch,
    Mode, Program, Prompt, Request, SessionStart, TurnSettings,
};
use anima_windows::job::{Job, SUSPENDED};
use std::{path::PathBuf, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    process::{Child, ChildStdin, Command},
    sync::mpsc,
};
use uuid::Uuid;

pub(super) struct Provider {
    _job: Job,
    child: Child,
    input: ChildStdin,
    pub events: mpsc::Receiver<DriveEvent>,
    program: Program,
    pub folder: PathBuf,
    session: Option<String>,
}
impl Provider {
    pub fn spawn(exe: PathBuf, folder: PathBuf, program: Program, id: Uuid) -> Option<Self> {
        let invocation = Launch {
            program,
            path: exe,
            mode: Mode::Ask,
            model: None,
            effort: None,
            session: SessionStart::New(id),
            mcp_config: None,
        }
        .invocation()
        .ok()?;
        let mut cmd = Command::new(invocation.program);
        cmd.args(invocation.args)
            .current_dir(&folder)
            .env_clear()
            .creation_flags(SUSPENDED)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        for key in [
            "USERPROFILE",
            "LOCALAPPDATA",
            "APPDATA",
            "SystemRoot",
            "TEMP",
            "TMP",
            "PATH",
            "PATHEXT",
            "COMSPEC",
            "USERNAME",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "HOMEDRIVE",
            "HOMEPATH",
        ] {
            if let Some(value) = std::env::var_os(key) {
                cmd.env(key, value);
            }
        }
        cmd.env("DISABLE_AUTOUPDATER", "1")
            .env("CODEX_MANAGED_BY_NPM", "1");
        let mut child = cmd.spawn().ok()?;
        let job = Job::start(child.id()?).ok()?;
        let input = child.stdin.take()?;
        let events = Self::events(child.stdout.take()?, program);
        Some(Self {
            _job: job,
            child,
            input,
            events,
            program,
            folder,
            session: None,
        })
    }
    fn events(stdout: tokio::process::ChildStdout, program: Program) -> mpsc::Receiver<DriveEvent> {
        let mut out = BufReader::new(stdout);
        let (tx, events) = mpsc::channel(32);
        tokio::spawn(async move {
            let mut claude = ClaudeDecoder::new();
            let mut codex = CodexDecoder::new();
            let mut line = Vec::new();
            loop {
                line.clear();
                if (&mut out)
                    .take(4 * 1024 * 1024)
                    .read_until(b'\n', &mut line)
                    .await
                    .is_err()
                    || !line.ends_with(b"\n")
                {
                    break;
                }
                let parsed = if program == Program::Codex {
                    codex.read(&line)
                } else {
                    claude.read(&line)
                };
                for event in parsed {
                    tx.send(event).await.ok()?;
                }
            }
            Some(())
        });
        events
    }
    pub fn stop(&mut self) {
        let _ = self.child.start_kill();
    }
    async fn send(&mut self, line: String) -> Option<()> {
        tokio::time::timeout(Duration::from_secs(10), async {
            self.input.write_all(line.as_bytes()).await.ok()?;
            if !line.ends_with('\n') {
                self.input.write_all(b"\n").await.ok()?;
            }
            self.input.flush().await.ok()
        })
        .await
        .ok()?
    }
    pub async fn ready(&mut self) -> Option<()> {
        if self.program == Program::ClaudeCode {
            return self.send(ClaudeInput::initialize("anima-initialize")).await;
        }
        self.send(CodexInput::initialize(1)).await?;
        self.reply(1).await?;
        self.send(CodexInput::initialized()).await?;
        let place = CodexPlace {
            folder: &self.folder,
            kept: None,
            mcp: None,
        };
        self.send(CodexInput::thread_start(2, place, Mode::Ask, None))
            .await?;
        self.session = Some(self.reply(2).await?["thread"]["id"].as_str()?.to_owned());
        Some(())
    }
    async fn reply(&mut self, id: i64) -> Option<serde_json::Value> {
        loop {
            if let DriveEvent::Reply {
                id: received,
                ok,
                result,
            } = self.events.recv().await?
                && received.json() == id
            {
                return ok.then_some(result);
            }
        }
    }
    pub async fn prompt(&mut self, prompt: &Prompt, id: i64) -> Option<()> {
        let line = if let Some(session) = &self.session {
            CodexInput::turn_start(
                id,
                session,
                prompt,
                &TurnSettings {
                    model: None,
                    effort: None,
                    speed: None,
                    mode: Some(Mode::Ask),
                    keeps: false,
                },
            )
        } else {
            ClaudeInput::prompt_with(prompt)
        };
        self.send(line).await
    }
    pub async fn answer(&mut self, request: &Request, answer: &Answer) -> Option<()> {
        let line = if self.session.is_some() {
            CodexInput::answer(request, answer)
        } else {
            ClaudeInput::answer(request, answer)
        };
        self.send(line.ok()?).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Exercise actual CreateProcess, job assignment, pipe startup and the Codex
    // handshake on a Windows host without sending a prompt to a real account.
    #[tokio::test]
    async fn supervised_windows_stdio_and_job_lifetime() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("fixture.rs");
        let exe = dir.path().join("provider with spaces.exe");
        std::fs::write(
            &file,
            r##"
fn main(){
    use std::io::BufRead;
    for line in std::io::stdin().lock().lines(){
        let s=line.unwrap();
        if s.contains("thread/start"){
            println!(r#"{{"id":2,"result":{{"thread":{{"id":"fixture"}}}}}}"#);
        } else if s.contains("\"initialize\"") {
            println!(r#"{{"id":1,"result":{{}}}}"#);
        }
    }
}
"##,
        )
        .unwrap();
        assert!(
            std::process::Command::new("rustc")
                .arg(file)
                .arg("-o")
                .arg(&exe)
                .status()
                .unwrap()
                .success()
        );
        let mut provider =
            Provider::spawn(exe, dir.path().to_owned(), Program::Codex, Uuid::now_v7()).unwrap();
        tokio::time::timeout(Duration::from_secs(15), provider.ready())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(provider.session.as_deref(), Some("fixture"));
        let pid = provider.child.id().unwrap();
        drop(provider);
        for _ in 0..50 {
            if !anima_windows::process::running(pid).unwrap_or(false) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("job child survived close");
    }
}
