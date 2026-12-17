//! Local, version-specific permission to supply a missing Code provider.
//! Only a digest of a compiled package is accepted. No command comes from the network.
mod archive;
use crate::config::{home::Home, private_file};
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

fn root(dir: &Path, pkg: &Package) -> PathBuf {
    dir.join(format!("provider-{}", pkg.sha256))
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
    let base = root(home.dir(), pkg);
    if !private_file::folder_private(&base).unwrap_or(false)
        || permission(home, pkg)? != *private_file::read(&base.join("installed.json")).ok()??
    {
        return None;
    }
    let folder = if name == "codex" {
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
        let program = if name == "codex" {
            agent_threads::drive::Program::Codex
        } else {
            agent_threads::drive::Program::ClaudeCode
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

async fn supply(home: &Home, name: &str, pkg: &'static Package) -> Option<()> {
    let dest = root(home.dir(), pkg);
    if provider(home, name).is_some() || existing(name) {
        return Some(());
    }
    if dest.try_exists().ok()? || !approved(home, name, pkg) {
        return None;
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
    for name in ["codex", "claude"] {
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
mod tests {
    use super::{CATALOG, archive};
    use std::{fs::File, io::Write as _};
    #[test]
    fn approved_catalog_has_complete_native_pairs_and_no_dynamic_paths() {
        assert_eq!(CATALOG.len(), 12);
        for os in ["linux", "darwin", "win32"] {
            for arch in ["x64", "arm64"] {
                for name in ["codex", "claude"] {
                    let item = &CATALOG[&format!("{name}-{os}-{arch}")];
                    let vendor = if name == "codex" {
                        "@openai/codex/"
                    } else {
                        "@anthropic-ai/claude-code-"
                    };
                    assert!(
                        item.source
                            .starts_with(&format!("https://registry.npmjs.org/{vendor}"))
                    );
                    assert!(item.source.contains(&item.version));
                    let main = if os == "win32" {
                        format!("/{name}.exe")
                    } else {
                        format!("/{name}")
                    };
                    assert!(item.files.iter().any(|(path, _)| path.ends_with(&main)));
                    for (path, hash) in &item.files {
                        assert!(
                            path.starts_with("package/")
                                && !path.contains([':', '\\'])
                                && !path.contains("..")
                        );
                        for pin in [hash, &item.sha256] {
                            assert_eq!(pin.len(), 64);
                            assert!(pin.bytes().all(|b| b.is_ascii_hexdigit()));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn rejected_archive_never_publishes_unverified_program() {
        let stage = tempfile::tempdir().unwrap();
        let path = stage.path().join("bad.tgz");
        File::create(&path)
            .unwrap()
            .write_all(b"not a package")
            .unwrap();
        let pkg = &CATALOG["claude-darwin-arm64"];
        assert!(archive::unpack(pkg, File::open(path).unwrap(), stage.path()).is_err());
        assert!(!stage.path().join("claude").exists());
    }
    #[test]
    #[ignore = "requires local npm archives from the signed catalog"]
    fn verify_native_archives() {
        let dir = std::path::PathBuf::from(std::env::var_os("ANIMA_TEST_ARCHIVES").unwrap());
        for (key, pkg) in &*CATALOG {
            let stage = tempfile::tempdir().unwrap();
            let path = dir.join(format!("{key}.tgz"));
            assert_eq!(
                archive::digest(File::open(&path).unwrap()).unwrap(),
                pkg.sha256
            );
            archive::unpack(pkg, File::open(path).unwrap(), stage.path()).unwrap();
        }
    }
}
