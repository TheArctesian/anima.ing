use std::{fs, num::NonZeroU32, os::unix::fs::PermissionsExt as _, path::PathBuf};

use tempfile::TempDir;

use super::*;

const IMAGE: &str = "system-images;android-36;google_apis;arm64-v8a";
const PROFILE: &str = "pixel_9";

struct Fixture {
    _temp: TempDir,
    home: Home,
    sdk: PathBuf,
    java: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let home = Home::at(temp.path().join("daemon"));
        let sdk = temp.path().join("sdk");
        let java = temp.path().join("java");
        for tool in [
            "sdk/emulator/emulator",
            "sdk/platform-tools/adb",
            "sdk/cmdline-tools/latest/bin/avdmanager",
            "java/bin/java",
        ] {
            let path = temp.path().join(tool);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, include_str!("tools-fixture.sh")).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let image = sdk.join(IMAGE.replace(';', "/"));
        fs::create_dir_all(&image).unwrap();
        fs::write(
            image.join("package.xml"),
            format!(r#"<sdk:sdk-repository xmlns:sdk="urn:example"><localPackage path="{IMAGE}"><revision><major>9</major></revision></localPackage></sdk:sdk-repository>"#),
        ).unwrap();
        Self {
            _temp: temp,
            home,
            sdk,
            java,
        }
    }

    fn open(&self) -> EmulatorLeases {
        EmulatorLeases::open(&self.home, &self.sdk, &self.java).unwrap()
    }
}

fn key(generation: u32) -> LeaseKey {
    LeaseKey {
        lease: Uuid::from_u128(0x393),
        generation: NonZeroU32::new(generation).unwrap(),
    }
}

fn spec() -> EmulatorSpec {
    EmulatorSpec::new(IMAGE.into(), PROFILE.into()).unwrap()
}

#[tokio::test]
async fn th137_uses_private_android_tools_and_fences_cleanup_before_reuse() {
    let fixture = Fixture::new();
    let mut leases = fixture.open();
    let mut stages = vec![];
    leases
        .prepare(key(1), spec(), |stage| stages.push(stage))
        .await
        .unwrap();
    assert_eq!(
        stages,
        [EmulatorStage::Provisioning, EmulatorStage::Booting]
    );
    leases
        .prepare(key(1), spec(), |_| panic!("already ready"))
        .await
        .unwrap();
    assert_eq!(
        leases.prepare(key(2), spec(), |_| {}).await,
        Err(EmulatorError::Conflict)
    );

    let saved = leases.journal.exact(key(1)).unwrap();
    let owned = leases.journal.scope(&saved).unwrap();
    fs::write(owned.device().join("config.ini"), "updated by emulator").unwrap();
    leases
        .prepare(key(1), spec(), |_| panic!("already ready"))
        .await
        .unwrap();
    let calls = fs::read_to_string(owned.root.join("calls")).unwrap();
    assert_eq!(calls.matches("create\n").count(), 1);
    assert_eq!(calls.matches("emulator\n").count(), 1);
    assert!(calls.contains("boot\n"));
    leases
        .reclaim(key(1), |stage| stages.push(stage))
        .await
        .unwrap();
    assert!(owned.absent().unwrap());
    assert_eq!(stages.last(), Some(&EmulatorStage::Reclaiming));
    assert_eq!(
        leases.prepare(key(1), spec(), |_| {}).await,
        Err(EmulatorError::Ended)
    );
    leases
        .reclaim(key(1), |_| panic!("already reclaimed"))
        .await
        .unwrap();
    leases.prepare(key(2), spec(), |_| {}).await.unwrap();
    assert_eq!(
        leases.reclaim(key(1), |_| {}).await,
        Err(EmulatorError::Conflict)
    );
    leases.reclaim(key(2), |_| {}).await.unwrap();
}

#[tokio::test]
async fn th137_owned_record_with_foreign_descriptor_is_never_deleted() {
    let fixture = Fixture::new();
    let mut leases = fixture.open();
    let entry = Entry::new(key(1), spec());
    let scope = leases.journal.scope(&entry).unwrap();
    leases.journal.save(key(1).lease, &entry).unwrap();
    fs::write(
        scope.avds.join(format!("{}.ini", scope.name)),
        "path=/tmp/somebody-elses.avd",
    )
    .unwrap();
    assert_eq!(
        leases.reclaim(key(1), |_| {}).await,
        Err(EmulatorError::Ownership)
    );
    assert_eq!(
        leases.prepare(key(1), spec(), |_| {}).await,
        Err(EmulatorError::Ended)
    );
    assert!(!scope.root.join("calls").exists());
}

#[tokio::test]
async fn th137_release_before_observable_creation_does_not_allow_later_prepare() {
    let fixture = Fixture::new();
    let mut leases = fixture.open();
    let entry = Entry::new(key(1), spec());
    leases.journal.save(key(1).lease, &entry).unwrap();
    assert_eq!(
        leases.reclaim(key(1), |_| {}).await,
        Err(EmulatorError::Unconfirmed)
    );
    drop(leases);

    let mut leases = fixture.open();
    assert_eq!(
        leases.prepare(key(1), spec(), |_| {}).await,
        Err(EmulatorError::Ended)
    );
    assert_eq!(
        leases.prepare(key(2), spec(), |_| {}).await,
        Err(EmulatorError::Conflict)
    );
    let scope = leases.journal.scope(&entry).unwrap();
    leases.sdk.create(&scope, &entry.spec).await.unwrap();
    assert_eq!(leases.resume_reclaims().await, [(key(1), Ok(()))]);
    assert!(scope.absent().unwrap());
}

#[tokio::test]
#[ignore = "requires an installed Android 36 ARM emulator and a local JDK"]
async fn th137_disposable_android_sdk_emulator_lifecycle() {
    let temp = tempfile::tempdir().unwrap();
    let home = Home::at(temp.path().join("daemon"));
    let sdk = std::env::var_os("ANIMA_TEST_ANDROID_SDK")
        .map(PathBuf::from)
        .expect("test SDK");
    let java = std::env::var_os("ANIMA_TEST_ANDROID_JAVA")
        .map(PathBuf::from)
        .expect("test JDK");
    let mut leases = EmulatorLeases::open(&home, &sdk, &java).unwrap();
    let result = leases
        .prepare(key(1), spec(), |stage| eprintln!("{stage:?}"))
        .await;
    let cleanup = leases.reclaim(key(1), |stage| eprintln!("{stage:?}")).await;
    assert_eq!(cleanup, Ok(()), "prepare returned {result:?}");
    assert_eq!(result, Ok(()));
}
