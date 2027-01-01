//! Local, version-specific permission to supply a missing Code provider.
//! Only a digest of a compiled package is accepted. No command comes from the network.
mod archive;
#[cfg(unix)]
mod remote;
use crate::config::{home::Home, private_file};
#[cfg(unix)]
pub(crate) use remote::{install_reviewed, missing};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::LazyLock,
};

#[derive(Deserialize, Serialize)]
struct Package {
    source: String,
    version: String,
    sha256: String,
    files: Vec<(String, String)>,
}
static CATALOG: LazyLock<BTreeMap<String, Package>> = LazyLock::new(|| {
    serde_json::from_str(daemon_core::agents::packages::NATIVE)
        .expect("compiled native package catalog")
});

fn package(name: &str) -> Option<&'static Package> {
    let os = match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        "linux" if !cfg!(target_env = "musl") => "linux",
        _ => return None,
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        _ => return None,
    };
    CATALOG.get(&format!("{name}-{os}-{arch}"))
}

fn current(name: &str) -> String {
    format!("installed-{name}")
}
fn root(dir: &Path, id: uuid::Uuid) -> PathBuf {
    dir.join(format!("provider-{id}"))
}
fn executable(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}
fn approval(name: &str) -> String {
    format!("allow-{name}.json")
}
fn permission(home: &Home, pkg: &Package) -> Option<Vec<u8>> {
    let config = home.read_config().ok()??;
    serde_json::to_vec(&(
        config.device,
        config.hub.as_text(),
        &pkg.source,
        &pkg.sha256,
    ))
    .ok()
}
fn approved(home: &Home, name: &str, pkg: &Package) -> bool {
    permission(home, pkg).is_some_and(|expected| {
        private_file::read(&home.dir().join(approval(name)))
            .ok()
            .flatten()
            .is_some_and(|value| *value == expected)
    })
}

pub(crate) fn provider(home: &Home, name: &str) -> Option<PathBuf> {
    let pkg = package(name)?;
    let bytes = private_file::read(&home.dir().join(current(name))).ok()??;
    let base = root(home.dir(), uuid::Uuid::from_slice(&bytes).ok()?);
    if !private_file::folder_private(&base).unwrap_or(false)
        || permission(home, pkg)? != *private_file::read(&base.join("installed.json")).ok()??
    {
        return None;
    }
    let folder = if matches!(name, "codex" | "opencode") {
        base.join("bin")
    } else {
        base
    };
    let path = folder.join(executable(name));
    path.symlink_metadata().ok()?.is_file().then_some(path)
}

#[cfg(unix)]
pub(crate) fn folder(name: &str, user: &str) -> Option<PathBuf> {
    let home = Home::locate(
        |key| {
            if key == "HOME" {
                Some(user.to_owned())
            } else {
                std::env::var(key).ok()
            }
        },
        cfg!(target_os = "macos"),
    )
    .ok()?;
    provider(&home, name)?.parent().map(Path::to_owned)
}

fn existing(name: &str) -> bool {
    #[cfg(unix)]
    {
        use crate::threads::runner::login;
        use agent_threads::drive::Program;
        let program = match name {
            "codex" => Program::Codex,
            "copilot" => Program::Copilot,
            "opencode" => Program::Opencode,
            _ => Program::ClaudeCode,
        };
        login::find(
            program,
            &login::of_the_daemon(),
            login::executable,
            login::trusted,
        )
        .is_some()
    }
    #[cfg(windows)]
    {
        crate::remote_code::installed(name).is_some()
    }
}

fn repair_lock(dir: &Path, name: &str) -> Option<std::fs::File> {
    let path = dir.join(format!("provider-{name}.lock"));
    let mut options = std::fs::OpenOptions::new();
    options.create(true).read(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options
            .mode(0o600)
            .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed());
    }
    let file = options.open(path).ok()?;
    file.try_lock().ok()?;
    Some(file)
}

async fn supply(home: &Home, name: &str, pkg: &'static Package) -> Option<()> {
    let id = uuid::Uuid::now_v7();
    let dest = root(home.dir(), id);
    if provider(home, name).is_some() || existing(name) {
        return Some(());
    }
    if dest.try_exists().ok()? || !approved(home, name, pkg) {
        return None;
    }
    // A desktop approval can coincide with the periodic repair. Only one
    // verified download per package may be in flight for this home.
    let _guard = repair_lock(home.dir(), name)?;
    if provider(home, name).is_some() || existing(name) {
        return Some(());
    }
    let file = archive::download(pkg, home.dir()).await?;
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    let stage = builder.prefix("stage-").tempdir_in(home.dir()).ok()?;
    let stage = tokio::task::spawn_blocking(move || {
        archive::unpack(pkg, file, stage.path())?;
        Ok::<_, std::io::Error>(stage)
    })
    .await
    .ok()?
    .ok()?;
    if !approved(home, name, pkg) || dest.try_exists().ok()? {
        return None;
    }
    private_file::write(stage.path(), "installed.json", &permission(home, pkg)?).ok()?;
    std::fs::rename(stage.path(), dest).ok()?;
    if !approved(home, name, pkg) {
        return None;
    }
    private_file::write(home.dir(), &current(name), id.as_bytes()).ok()?;
    provider(home, name).map(|_| ())
}

/// Reconcile a local approval at startup or after an explicit review.
///
/// # Errors
/// A stale digest, inaccessible enrollment or failed verification stops installation.
pub async fn reconcile(home: &Home, request: Option<&str>) -> Result<(), std::io::Error> {
    let denied = || std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    #[cfg(unix)]
    if private_file::running_user()? == 0 {
        return Err(denied());
    }
    if !private_file::folder_private(home.dir())? {
        return Err(denied());
    }
    let mut rows = Vec::new();
    for name in ["codex", "claude", "copilot", "opencode"] {
        let Some(pkg) = package(name) else { continue };
        if request == Some("review") {
            rows.push(serde_json::json!({"name":name,"source":pkg.source,"version":pkg.version,"sha256":pkg.sha256,"approved":approved(home,name,pkg),"available":provider(home,name).is_some()||existing(name)}));
        } else if request == Some(pkg.sha256.as_str()) {
            private_file::write(
                home.dir(),
                &approval(name),
                &permission(home, pkg).ok_or_else(denied)?,
            )
            .map_err(|_| denied())?;
            return supply(home, name, pkg)
                .await
                .ok_or_else(|| std::io::Error::other("Could not verify or install the provider"));
        } else if request == Some(format!("disable-{}", pkg.sha256).as_str()) {
            return private_file::write(home.dir(), &approval(name), b"null").map_err(|_| denied());
        } else if request.is_none()
            && approved(home, name, pkg)
            && supply(home, name, pkg).await.is_none()
        {
            eprintln!(
                "Could not install the approved {name} package. Review Code tools on this computer."
            );
        }
    }
    if request == Some("review") {
        println!("{}", serde_json::Value::Array(rows));
    } else if request.is_some() {
        return Err(denied());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
