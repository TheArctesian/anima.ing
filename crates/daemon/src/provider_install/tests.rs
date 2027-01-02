use super::{CATALOG, archive};
use std::{fs::File, io::Write as _};
#[test]
fn approved_catalog_has_complete_native_pairs_and_no_dynamic_paths() {
    // GitHub Copilot and OpenCode are pinned only where their package was read and run (TH261,
    // TH262).
    assert_eq!(CATALOG.len(), 14);
    check_pin("darwin", "arm64", "copilot");
    check_pin("darwin", "arm64", "opencode");
    for os in ["linux", "darwin", "win32"] {
        for arch in ["x64", "arm64"] {
            for name in ["codex", "claude"] {
                check_pin(os, arch, name);
            }
        }
    }
}

fn check_pin(os: &str, arch: &str, name: &str) {
    let item = &CATALOG[&format!("{name}-{os}-{arch}")];
    let vendor = match name {
        "codex" => "@openai/codex/",
        "copilot" => "@github/copilot-",
        "opencode" => "@opencode/cli-",
        _ => "@anthropic-ai/claude-code-",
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
            path.starts_with("package/") && !path.contains([':', '\\']) && !path.contains("..")
        );
        for pin in [hash, &item.sha256] {
            assert_eq!(pin.len(), 64);
            assert!(pin.bytes().all(|b| b.is_ascii_hexdigit()));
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

#[tokio::test]
#[ignore = "downloads pinned npm archives into a disposable profile"]
async fn restore_missing_program_and_keep_disabled_copy() {
    use super::{approved, package, provider, reconcile};
    use crate::config::{Config, home::Home, origin::Origin};
    let folder = tempfile::tempdir().unwrap();
    let home = Home::at(folder.path().join("private"));
    home.ensure().unwrap();
    let config = Config {
        device: uuid::Uuid::now_v7(),
        device_name: "Local test".into(),
        hub: Origin::default_hub(),
    };
    home.write_config(&config).unwrap();
    let mut checked = 0;
    for name in ["claude", "codex"] {
        if super::existing(name) {
            continue;
        }
        let pkg = package(name).unwrap();
        assert!(!approved(&home, name, pkg));
        reconcile(&home, Some(&pkg.sha256)).await.unwrap();
        let installed = provider(&home, name).unwrap();
        assert!(installed.is_file());
        // Delete only the freshly installed test executable to exercise automatic repair.
        std::fs::remove_file(&installed).unwrap();
        reconcile(&home, None).await.unwrap();
        let restored = provider(&home, name).unwrap();
        assert_ne!(installed, restored);
        assert!(restored.is_file());
        reconcile(&home, Some(&format!("disable-{}", pkg.sha256)))
            .await
            .unwrap();
        assert!(!approved(&home, name, pkg));
        assert_eq!(provider(&home, name), Some(restored));
        checked += 1;
    }
    assert!(
        checked > 0,
        "requires a profile missing at least one native CLI"
    );
    #[cfg(windows)]
    assert_eq!(
        checked, 2,
        "the isolated Windows runner should exercise both providers"
    );
}

#[test]
fn simultaneous_repair_and_review_have_one_writer_per_package() {
    let dir = tempfile::tempdir().unwrap();
    let first = super::repair_lock(dir.path(), "claude").unwrap();
    assert!(super::repair_lock(dir.path(), "claude").is_none());
    assert!(super::repair_lock(dir.path(), "codex").is_some());
    drop(first);
    assert!(super::repair_lock(dir.path(), "claude").is_some());
}
