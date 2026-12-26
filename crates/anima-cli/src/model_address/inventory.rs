use std::fs::File;
use std::io::Read as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
#[cfg(target_os = "linux")]
use std::path::PathBuf;

use base64::Engine as _;
use rustix::fs::{Mode, OFlags, open, openat};
use serde::Deserialize;
use uuid::Uuid;
use zeroize::Zeroizing;

#[cfg(target_os = "macos")]
use super::peer::RuntimeProcess;
use super::peer::RuntimeTree;
use super::policy::Refusal;

const MAX_FILE: u64 = 64 << 10;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventory {
    version: u32,
    device: Uuid,
    written: chrono::DateTime<chrono::Utc>,
    servers: Vec<Server>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Server {
    #[serde(rename = "server")]
    id: Uuid,
    runtime: String,
    #[serde(rename = "modelId")]
    pub model_id: Option<String>,
    pub port: u16,
    #[serde(deserialize_with = "read_secret")]
    pub key: Zeroizing<String>,
    tree: Tree,
    copies: Vec<CopyLoad>,
    #[serde(skip)]
    pub(super) dispatch: Option<placement::Dispatch>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Tree {
    #[cfg(target_os = "linux")]
    Linux(LinuxTree),
    #[cfg(target_os = "macos")]
    Mac(MacTree),
}

#[cfg(target_os = "linux")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LinuxTree {
    cgroup: PathBuf,
}

#[cfg(target_os = "macos")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MacTree {
    processes: Vec<Process>,
}

#[cfg(target_os = "macos")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Process {
    pid: u32,
    started: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CopyLoad {
    copy: Uuid,
    load: Load,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Load {
    Loading,
    Ready,
    Active,
    Unloading,
}

impl Server {
    pub fn engine(&self) -> &'static str {
        match self.runtime.as_str() {
            "magnitude" => "magnitude",
            "rustingstrata" => "rustingstrata",
            _ => "llama.cpp",
        }
    }
    fn valid_target(&self) -> bool {
        match (&self.model_id, self.runtime.as_str()) {
            (Some(id), "magnitude") => {
                self.copies.len() == 1
                    && id.starts_with("local:")
                    && id.len() > 6
                    && id.len() <= 512
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b":_-.".contains(&b))
            }
            (Some(id), "rustingstrata") => {
                matches!(&self.copies[..], [one] if !one.copy.is_nil() && *id == one.copy.to_string())
            }
            (None, "llama_server" | "mlx_lm" | "vllm") => true,
            _ => false,
        }
    }

    pub fn take_tree(&mut self) -> RuntimeTree {
        match &mut self.tree {
            #[cfg(target_os = "linux")]
            Tree::Linux(tree) => RuntimeTree::Cgroup(std::mem::take(&mut tree.cgroup)),
            #[cfg(target_os = "macos")]
            Tree::Mac(tree) => processes(std::mem::take(&mut tree.processes)),
        }
    }
}

#[cfg(target_os = "macos")]
fn processes(listed: Vec<Process>) -> RuntimeTree {
    RuntimeTree::Processes(
        listed
            .into_iter()
            .map(|process| RuntimeProcess {
                pid: process.pid,
                started: process.started,
            })
            .collect(),
    )
}

fn runtime_tree(tree: Tree) -> RuntimeTree {
    match tree {
        #[cfg(target_os = "linux")]
        Tree::Linux(tree) => RuntimeTree::Cgroup(tree.cgroup),
        #[cfg(target_os = "macos")]
        Tree::Mac(tree) => processes(tree.processes),
    }
}

fn read_secret<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Zeroizing<String>, D::Error> {
    String::deserialize(deserializer).map(Zeroizing::new)
}

pub(super) fn private(file: &File, mode: u32, directory: bool) -> Result<(), Refusal> {
    let metadata = file.metadata().map_err(|_| Refusal::NODE)?;
    if !no_grants(file).map_err(|_| Refusal::NODE)?
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o7777 != mode
        || if directory {
            !metadata.is_dir()
        } else {
            !metadata.is_file()
        }
    {
        return Err(Refusal::NODE);
    }
    Ok(())
}

pub(super) mod placement;
pub(super) mod speech;

pub(super) fn private_bytes(folder: &Path, name: &str) -> Result<Zeroizing<Vec<u8>>, Refusal> {
    let flags = OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::RDONLY | OFlags::NONBLOCK;
    let dir = File::from(
        open(folder, flags | OFlags::DIRECTORY, Mode::empty()).map_err(|_| Refusal::NODE)?,
    );
    private(&dir, 0o700, true)?;
    let file = File::from(openat(&dir, name, flags, Mode::empty()).map_err(|_| Refusal::NODE)?);
    private(&file, 0o600, false)?;
    let mut bytes = Zeroizing::new(Vec::new());
    file.take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Refusal::NODE)?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(Refusal::NODE);
    }
    Ok(bytes)
}

fn read(folder: &Path, port: u16) -> Result<Inventory, Refusal> {
    let bytes = private_bytes(folder, "servers.json")?;
    let list: Inventory = serde_json::from_slice(&bytes).map_err(|_| Refusal::NODE)?;
    let valid = list.version == 1
        && list.servers.len() <= 16
        && list
            .servers
            .iter()
            .map(|server| server.copies.len())
            .sum::<usize>()
            <= 64
        && list.servers.iter().all(|server| {
            server.valid_target()
                && (41000..42000).contains(&server.port)
                && server.port != port
                && base64::engine::general_purpose::STANDARD
                    .decode(server.key.as_bytes())
                    .map(Zeroizing::new)
                    .is_ok_and(|key| key.len() == 32)
        });
    if !valid {
        return Err(Refusal::NODE);
    }
    Ok(list)
}

pub(super) fn for_copy(
    folder: &Path,
    port: u16,
    route: &super::hub::Route,
) -> Result<Server, Refusal> {
    let list = read(folder, port)?;
    if list.device != route.node.id {
        return Err(Refusal::NODE);
    }
    let mut matches = list.servers.into_iter().filter(|entry| {
        entry.id == route.server
            && entry.copies.iter().any(|load| {
                load.copy == route.copy && matches!(load.load, Load::Ready | Load::Active)
            })
    });
    let mut one = matches.next().ok_or(Refusal::BUSY)?;
    if matches.next().is_some() {
        return Err(Refusal::NODE);
    }
    if route.engine != one.engine() {
        return Err(Refusal::BUSY);
    }
    one.dispatch = placement::read(folder, list.device, list.written, (route.copy, &one));
    Ok(one)
}

#[cfg(target_os = "macos")]
fn no_grants(file: &File) -> std::io::Result<bool> {
    use std::os::fd::AsFd as _;
    let acl = calcifer_macos_acl::read_acl(file.as_fd())?;
    Ok(acl
        .entries
        .iter()
        .all(|entry| entry.tag == calcifer_macos_acl::TAG_DENY))
}

#[cfg(target_os = "linux")]
fn no_grants(file: &File) -> std::io::Result<bool> {
    use rustix::io::Errno;
    for name in ["system.posix_acl_access", "system.posix_acl_default"] {
        match rustix::fs::fgetxattr_query(file, name) {
            Ok(_) => return Ok(false),
            Err(Errno::NODATA | Errno::OPNOTSUPP) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(true)
}

#[cfg(all(test, target_os = "linux"))]
mod worker_tests;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_one_magnitude_copy_can_override_the_local_model_id() {
        let entry = json!({"server":Uuid::now_v7(),"runtime":"magnitude","port":41100,
            "modelId":"local:qwen:123","key":"fixture","tree":{"cgroup":"/sys/fs/cgroup/fixture"},
            "copies":[{"copy":Uuid::now_v7(),"load":"ready"}]});
        let valid = |v| serde_json::from_value::<Server>(v).unwrap().valid_target();
        assert!(valid(entry.clone()));
        for (name, value) in [
            ("runtime", json!("llama_server")),
            ("modelId", json!(null)),
            ("modelId", json!("local:../bad")),
            ("copies", json!([])),
        ] {
            let mut altered = entry.clone();
            altered[name] = value;
            assert!(!valid(altered));
        }
    }
}
