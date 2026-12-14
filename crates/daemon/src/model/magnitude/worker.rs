use rustix::process::{Pid, test_kill_process_group};
use std::fs::{self, File};
use std::io::Read as _;
use std::net::SocketAddrV4;
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use crate::model::{fetch::Hashed, tree};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::process::{Child, Command};
use tokio::time::timeout;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{Error, Result, Setup, api::Api, budget::CONTEXT};

const BUILD: &str = "0.1.0+src.24be303943739d971b3e0b89";
pub(super) const SHA: &str = "5b6a5c0d06cbf4e436837d20da891b3314b6742b4aacedb04a75a2fb395345e6";
pub(super) const SIZE: u64 = 190_471_080;

/// Check a private snapshot before unpacking. The caller cannot exchange the input after the check.
pub(super) fn install(archive: &Path, root: &Path) -> Result<()> {
    let mut source = File::open(archive)?;
    if !source.metadata()?.is_file() || source.metadata()?.len() != SIZE {
        return Err(Error::Release);
    }
    let path = root.join("release.tgz");
    let mut target = File::create_new(&path)?;
    let mut hash = Hashed::new(&mut target, SIZE);
    let mut buf = vec![0; 64 << 10];
    loop {
        let n = source.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.write(&buf[..n]).map_err(|_| Error::Release)?;
    }
    if hash.sha256() != SHA {
        return Err(Error::Release);
    }
    let input = flate2::read::GzDecoder::new(File::open(path)?);
    tar::Archive::new(input).unpack(root)?;
    let manifest = json!({"schemaVersion":1,"nativeBuild":BUILD});
    fs::write(root.join("installation.json"), manifest.to_string())?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Ready {
    r#type: String,
    protocol_version: u32,
    api_version: u32,
    native_build: String,
    instance_id: Uuid,
    pid: u32,
    origin: String,
}

fn port(line: &str, id: Uuid, pid: u32) -> Result<u16> {
    let raw = line
        .strip_prefix("MAGNITUDE_ICN_READY ")
        .ok_or(Error::Listener)?;
    let record: Ready = serde_json::from_str(raw).map_err(|_| Error::Listener)?;
    let addr: SocketAddrV4 = record
        .origin
        .strip_prefix("http://")
        .and_then(|s| s.parse().ok())
        .ok_or(Error::Listener)?;
    if record.r#type != "icn_ready"
        || record.protocol_version != 1
        || record.api_version != 2
        || record.native_build != BUILD
        || record.instance_id != id
        || record.pid != pid
        || *addr.ip() != std::net::Ipv4Addr::LOCALHOST
        || addr.port() == 0
    {
        return Err(Error::Listener);
    }
    Ok(addr.port())
}

pub(super) struct Worker {
    child: Child,
    id: Uuid,
    key: Zeroizing<String>,
}

pub(super) struct Config {
    pub id: Uuid,
    pub key: Zeroizing<String>,
    pub arguments: Vec<String>,
    pub cuda: std::path::PathBuf,
}

pub(super) fn configure(setup: &Setup, root: &Path, port: u16) -> Result<Config> {
    let metadata = fs::metadata(&setup.cache)?;
    if metadata.uid() != rustix::process::getuid().as_raw() || metadata.mode() & 0o077 != 0 {
        return Err(Error::Usage);
    }
    let config = json!({"roots":[{"kind":"Folder","path":setup.folder,"enabled":true}],
            "added":[],"hidden":[],"drafters":[]});
    fs::write(root.join("local.json"), config.to_string())?;
    let id = Uuid::now_v7();
    let mut random = Zeroizing::new([0u8; 32]);
    getrandom::fill(random.as_mut()).map_err(|_| Error::Listener)?;
    let key = Zeroizing::new(STANDARD.encode(random.as_slice()));
    let cuda = setup.cache.join("cuda");
    fs::create_dir_all(&cuda)?;
    let path = |name: &str| {
        root.join(name)
            .to_str()
            .map(str::to_owned)
            .ok_or(Error::Usage)
    };
    let arguments = vec![
        "serve".into(),
        "--bind".into(),
        format!("127.0.0.1:{port}"),
        "--plain".into(),
        "--instance-id".into(),
        id.to_string(),
        "--installation".into(),
        path("installation.json")?,
        "--model-store".into(),
        path("store")?,
        "--cache-root".into(),
        setup.cache.to_str().ok_or(Error::Usage)?.to_owned(),
        "--local-models-config".into(),
        path("local.json")?,
        "--weight-cap".into(),
        setup.budget.weights.to_string(),
        "--context-tokens".into(),
        CONTEXT.to_string(),
    ];
    Ok(Config {
        id,
        key,
        arguments,
        cuda,
    })
}

impl Worker {
    pub fn start(setup: &Setup, root: &Path) -> Result<Self> {
        let Config {
            id,
            key,
            arguments,
            cuda,
        } = configure(setup, root, 0)?;
        let child = Command::new(root.join("bin/magnitude-inference"))
            .current_dir(root)
            .env_clear()
            .env("HOME", root)
            .env("CUDA_CACHE_PATH", cuda)
            .env("TMPDIR", root)
            .env("PATH", "/usr/bin:/bin")
            .env("MAGNITUDE_ICN_AUTH_TOKEN", key.as_str())
            .args(arguments)
            .arg("--exit-on-stdin-eof")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()?;
        Ok(Self { child, id, key })
    }

    pub async fn check(&mut self, setup: &Setup) -> Result<Value> {
        let pid = self.child.id().ok_or(Error::Listener)?;
        let identity = tree::identity(i32::try_from(pid).map_err(|_| Error::Listener)?)
            .ok_or(Error::Listener)?;
        let stdout = self.child.stdout.as_mut().ok_or(Error::Listener)?;
        let mut reader = BufReader::new(stdout.take(65536));
        let mut line = String::new();
        timeout(Duration::from_secs(45), reader.read_line(&mut line))
            .await
            .map_err(|_| Error::Deadline)??;
        if !line.ends_with('\n') {
            return Err(Error::Listener);
        }
        let port = port(&line, self.id, pid)?;
        let api = Api::new(port, self.key.clone(), identity)?;
        api.check(setup).await
    }

    pub async fn shutdown(mut self) -> Result<&'static str> {
        let group = self
            .child
            .id()
            .and_then(|pid| Pid::from_raw(i32::try_from(pid).ok()?))
            .ok_or(Error::Shutdown)?;
        // ICN treats EOF as owner loss. Hold the pipe outside Child so wait()
        // cannot close it before the graceful shutdown deadline.
        let mut control = self.child.stdin.take().ok_or(Error::Shutdown)?;
        let sent = control.write_all(b"{\"type\":\"shutdown\"}\n").await;
        let exit = if let Ok(status) = timeout(Duration::from_mins(1), self.child.wait()).await {
            if !status?.success() {
                return Err(Error::Shutdown);
            }
            "graceful"
        } else {
            // The pinned ICN's watchdog terminates its own process group on EOF.
            // Accept this path only after a confirmed watchdog exit and empty group.
            drop(control);
            let Ok(status) = timeout(Duration::from_secs(5), self.child.wait()).await else {
                self.child.kill().await?;
                return Err(Error::Shutdown);
            };
            let status = status?;
            if status.signal() != Some(9) && status.code() != Some(91) {
                return Err(Error::Shutdown);
            }
            "watchdog"
        };
        sent?;
        for _ in 0..50 {
            if test_kill_process_group(group) == Err(rustix::io::Errno::SRCH) {
                return Ok(exit);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err(Error::Shutdown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn shutdown_sends_the_parent_command_and_keeps_the_pipe_open() {
        // An EOF before the worker exits would trigger ICN's parent-loss watchdog.
        let child = Command::new("/bin/bash")
            .env_clear()
            .args([
                "-c",
                r#"IFS= read -r cmd && [[ "$cmd" == '{"type":"shutdown"}' ]] || exit 1
                IFS= read -r -t 0.1 extra
                [[ $? -gt 128 ]]"#,
            ])
            .stdin(Stdio::piped())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let worker = Worker {
            child,
            id: Uuid::nil(),
            key: Zeroizing::new(String::new()),
        };
        assert_eq!(worker.shutdown().await.unwrap(), "graceful");
    }

    #[test]
    fn readiness_binds_the_origin_to_the_spawned_build_and_process() {
        let id = Uuid::now_v7();
        let record = json!({"type":"icn_ready","protocolVersion":1,"apiVersion":2,
            "nativeBuild":BUILD,"pid":42,"instanceId":id,"origin":"http://127.0.0.1:41005"});
        let read = |v: &Value| port(&format!("MAGNITUDE_ICN_READY {v}"), id, 42);
        assert_eq!(read(&record).unwrap(), 41005);
        for (field, wrong) in [
            ("pid", json!(45)),
            ("instanceId", json!(Uuid::nil())),
            ("apiVersion", json!(1)),
            ("nativeBuild", json!("unapproved")),
            ("origin", json!("http://127.0.0.1:5000@other:80")),
            ("origin", json!("http://127.0.0.1:0")),
            ("origin", json!("http://0.0.0.0:8080")),
        ] {
            let mut invalid = record.clone();
            invalid[field] = wrong;
            assert!(matches!(read(&invalid), Err(Error::Listener)));
        }
    }

    #[test]
    fn refuses_unpinned_archive_before_unpacking() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("worker");
        fs::write(&path, b"not a release").unwrap();
        assert!(matches!(install(&path, folder.path()), Err(Error::Release)));
        assert!(!folder.path().join("bin").exists());
    }
}
