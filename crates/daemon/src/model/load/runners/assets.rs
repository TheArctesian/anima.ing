//! Uses `RustingStrata` by Vasyl Trefilov. Fetch upstream files only in the
//! daemon's isolated fetch child. Never run Python or install a package.
use crate::model::{fetch, folders, install};
use daemon_core::model_work::{
    cause::Cause,
    releases::fetch::{FetchOrder, download_deadline},
};
use std::{
    fs::File,
    io::{self, Read},
    os::unix::fs::PermissionsExt as _,
    path::Path,
};
use tempfile::TempDir;

struct Asset {
    url: &'static str,
    size: u64,
    sha: &'static str,
    hosts: &'static [&'static str],
}
const PROGRAM: Asset = Asset {
    url: "https://github.com/RustingStudio/RustingStrata/releases/download/v1.8.5/rustingstrata-linux-x86_64",
    size: 34_553_352,
    sha: "e540a2008f7f70496245c954280025b7ac8ce5f8806ccba5667960206cf91b35",
    hosts: &[
        "github.com",
        "release-assets.githubusercontent.com",
        "objects.githubusercontent.com",
    ],
};
const NOTICE: Asset = Asset {
    url: "https://raw.githubusercontent.com/RustingStudio/RustingStrata/v1.8.5/LICENSE.md",
    size: 3003,
    sha: "4c9f9033588ba45efa888d96a6d3d7354a075300a984722acf28013b9c8c4e57",
    hosts: &["raw.githubusercontent.com"],
};
const CUDA: Asset = Asset {
    url: concat!(
        "https://files.pythonhosted.org/packages/05/6b/32f747947df2da6994e999492ab306a903659555dddc0fbdeb9d71f75e52/",
        "nvidia_cuda_nvrtc_cu12-12.8.93-py3-none-manylinux2010_x86_64.manylinux_2_12_x86_64.whl"
    ),
    size: 88_040_029,
    sha: "a7756528852ef889772a84c6cd89d41dfa74667e24cca16bb31f8f061e3e9994",
    hosts: &["files.pythonhosted.org"],
};

pub(in crate::model) fn download(order: &FetchOrder) -> Result<(), Cause> {
    let item = [NOTICE, PROGRAM, CUDA]
        .into_iter()
        .find(|a| a.url == order.address && a.sha == order.sha256 && a.size == order.size_bytes)
        .ok_or(Cause::RuntimeNotConfigured)?;
    let dir = Path::new(&order.archive_folder);
    if folders::free_bytes(dir).map_err(|_| Cause::LimitDisk)?
        < item.size + install::DEFAULT_RESERVE
    {
        return Err(Cause::LimitDisk);
    }
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|_| Cause::LimitDisk)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Cause::FetchFailed)?;
    let transfer = fetch::download(item.url, item.hosts, item.size, file.as_file_mut());
    let digest = fetch::child::within(&runtime, download_deadline(item.size), transfer)
        .ok_or(Cause::SourceFailed)??;
    if digest != item.sha {
        return Err(Cause::Checksum);
    }
    file.persist_noclobber(dir.join(item.sha))
        .map_err(|_| Cause::LimitDisk)?;
    Ok(())
}

pub(super) async fn prepare(state: &Path, launcher: &Path) -> Option<()> {
    let cache = state.join("rustingstrata");
    folders::private_below(state, Path::new("rustingstrata/cuda")).ok()?;
    folders::private_below(state, Path::new("servers")).ok()?;
    if folders::free_bytes(state).ok()? < install::DEFAULT_RESERVE + (1 << 30) {
        return None;
    }
    for item in [NOTICE, CUDA, PROGRAM] {
        if cache.join(item.sha).try_exists().ok()? {
            continue;
        }
        let order = FetchOrder {
            runtime: "rustingstrata".into(),
            address: item.url.into(),
            sha256: item.sha.into(),
            size_bytes: item.size,
            archive_folder: cache.to_str()?.to_owned(),
            unpack_folder: String::new(),
            reserve: install::DEFAULT_RESERVE,
            parent: std::process::id(),
        };
        fetch::spawn::fetch_in_child(launcher, &order, download_deadline(item.size))
            .await
            .ok()?;
    }
    Some(())
}

fn snapshot(dir: &Path, asset: &Asset, target: &Path) -> io::Result<()> {
    let (mut src, size) = crate::model::load::files::open(&dir.join(asset.sha))
        .map_err(|_| io::ErrorKind::InvalidInput)?;
    if size != asset.size {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut file = File::create_new(target)?;
    let mut output = fetch::Hashed::new(&mut file, asset.size);
    let mut buffer = vec![0; 64 << 10];
    loop {
        let count = src.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        output
            .write(&buffer[..count])
            .map_err(|_| io::ErrorKind::InvalidData)?;
    }
    if output.sha256() != asset.sha {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(())
}

pub(super) fn install(state: &Path) -> io::Result<TempDir> {
    let cache = state.join("rustingstrata");
    let root = tempfile::Builder::new()
        .prefix("rustingstrata-")
        .tempdir_in(state.join("servers"))?;
    let dir = root.path();
    let executable = dir.join("rustingstrata-linux-x86_64");
    snapshot(&cache, &NOTICE, &dir.join("LICENSE.md"))?;
    snapshot(&cache, &PROGRAM, &executable)?;
    let wheel = dir.join("nvrtc.whl");
    snapshot(&cache, &CUDA, &wheel)?;
    let mut zip = zip::ZipArchive::new(File::open(wheel)?)?;
    for name in ["libnvrtc.so.12", "libnvrtc-builtins.so.12.8"] {
        let mut source = zip.by_name(&format!("nvidia/cuda_nvrtc/lib/{name}"))?;
        if source.size() > 110_000_000 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut dst = File::create_new(dir.join(name))?;
        if io::copy(&mut source, &mut dst)? != source.size() {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
    std::fs::set_permissions(executable, std::fs::Permissions::from_mode(0o700))?;
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_list_pins_the_unmodified_worker() {
        let list: serde_json::Value =
            serde_json::from_str(include_str!("../../../../../../release/runtime-list.json"))
                .unwrap();
        assert!(
            list["runtimes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["runtime"] == "rustingstrata"
                    && r["version"] == "1.8.5"
                    && r["backend"] == "cuda"
                    && r["os"] == "linux"
                    && r["architecture"] == "x86_64"
                    && r["program"] == "rustingstrata-linux-x86_64"
                    && r["sha256"] == PROGRAM.sha)
        );
    }

    #[test]
    fn substituted_archive_fails_before_unpack_and_urls_are_not_user_controlled() {
        let dir = tempfile::tempdir().unwrap();
        let mut order = FetchOrder {
            reserve: install::DEFAULT_RESERVE,
            runtime: "rustingstrata".into(),
            address: PROGRAM.url.into(),
            size_bytes: PROGRAM.size,
            sha256: PROGRAM.sha.into(),
            archive_folder: dir.path().to_str().unwrap().into(),
            unpack_folder: String::new(),
            parent: std::process::id(),
        };
        order.address.push_str(".other");
        assert_eq!(download(&order), Err(Cause::RuntimeNotConfigured));
        let item = Asset { size: 3, ..NOTICE };
        std::fs::write(dir.path().join(item.sha), b"abc").unwrap();
        assert!(snapshot(dir.path(), &item, &dir.path().join("target")).is_err());
    }
}
