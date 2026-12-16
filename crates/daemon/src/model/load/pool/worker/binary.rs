//! Discovery and launch share the same checks. The operator may pin a
//! separate standalone binary, but a discovered worker always belongs to
//! the complete catalog release, including libraries loaded via `@loader_path`.
use super::Binary;
use crate::model::install;
use daemon_core::model_work::{
    memory::pool::RELEASE,
    names::{Backend, Runtime},
    releases::{Release, catalog},
};

const CUDA: &str = "7f8f4a788f8c2fee8d2ead139d1a0d97e2336051dff0115f2847229da1dbb156";
const METAL: &str = "49328546e556f1e8700ef3b3434524ac5d3ae05dbbfde288bd4616c1ddc79a3e";
pub(in crate::model::load::pool) const DIGEST: &str = if cfg!(target_os = "macos") {
    METAL
} else {
    CUDA
};

pub(in crate::model::load::pool) async fn checked(bin: &Binary, automatic: bool) -> Option<()> {
    let file = bin.clone();
    tokio::task::spawn_blocking(move || verified(&file))
        .await
        .ok()??;
    if automatic {
        let backend = if cfg!(target_os = "macos") {
            Backend::Metal
        } else {
            Backend::Cuda
        };
        let release = Release {
            runtime: Runtime::LlamaServer,
            version: RELEASE.to_owned(),
            backend,
        };
        let bundle = catalog::defaults()
            .find(&release, std::env::consts::OS, std::env::consts::ARCH)
            .ok()?
            .bundle?;
        install::check(backend, Some(bundle)).await.ok()?;
        install::verify(&bin.path, Some(bundle)).await.ok()?;
    }
    Some(())
}

fn verified(bin: &Binary) -> Option<()> {
    use rustix::fs::{Mode, OFlags};
    use sha2::{Digest, Sha256};
    use std::io::Read as _;
    if bin.sha256 != DIGEST || !bin.path.is_absolute() {
        return None;
    }
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = std::fs::File::from(rustix::fs::open(&bin.path, flags, Mode::empty()).ok()?);
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut hash = Sha256::new();

    let mut src = file.take(64 << 20);
    let mut bytes = vec![0; 65536];
    loop {
        let n = src.read(&mut bytes).ok()?;
        if n == 0 {
            break;
        }
        hash.update(bytes.get(..n)?);
    }
    if src.limit() == 0 {
        return None;
    }
    (crate::model::fetch::hex(&hash.finalize()) == bin.sha256).then_some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_worker_digests_are_in_the_release_input() {
        let bytes = include_bytes!("../../../../../../../release/runtime-list.json");
        let input: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        let runtimes = input["runtimes"].as_array().unwrap();
        let program = format!("llama-{RELEASE}/ggml-rpc-server");
        for (os, arch, backend, digest) in [
            ("linux", "x86_64", "cuda", CUDA),
            ("macos", "aarch64", "metal", METAL),
        ] {
            assert!(runtimes.iter().any(|r| r["os"] == os
                && r["architecture"] == arch
                && r["backend"] == backend
                && r["version"] == RELEASE
                && r["program"] == program
                && r["sha256"] == digest));
        }
    }

    #[tokio::test]
    async fn discovery_and_explicit_start_reject_a_replaced_binary() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ggml-rpc-server");
        std::fs::write(&path, "wrong").unwrap();
        let bin = Binary {
            path,
            sha256: DIGEST.into(),
        };
        assert!(checked(&bin, true).await.is_none());
        assert!(checked(&bin, false).await.is_none());
    }
}
