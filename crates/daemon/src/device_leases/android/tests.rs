use std::time::Duration;
use std::{fs, num::NonZeroU32, os::unix::fs::PermissionsExt as _, path::PathBuf};

use tempfile::TempDir;

use super::*;

pub(crate) const IMAGE: &str = "system-images;android-36;google_apis;arm64-v8a";
pub(crate) const PROFILE: &str = "pixel_9";

static FIXTURE_PORTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub(crate) async fn fixture_port_guard() -> tokio::sync::MutexGuard<'static, ()> {
    FIXTURE_PORTS.lock().await
}

pub(crate) struct Fixture {
    _temp: TempDir,
    home: Home,
    sdk: PathBuf,
    java: PathBuf,
}

impl Fixture {
    pub(crate) fn new() -> Self {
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

    pub(crate) fn open(&self) -> EmulatorLeases {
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
    let _ports = fixture_port_guard().await;
    let fixture = Fixture::new();
    let mut leases = fixture.open();
    let mut stages = vec![];
    assert_eq!(leases.screen_ready().next(), None);
    leases
        .prepare(key(1), spec(), |stage| stages.push(stage))
        .await
        .unwrap();
    assert_eq!(
        stages,
        [EmulatorStage::Provisioning, EmulatorStage::Booting]
    );
    assert_eq!(leases.screen_ready().collect::<Vec<_>>(), [key(1)]);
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
    assert_eq!(leases.screen_ready().next(), None);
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
async fn th143_captures_only_the_current_owned_device_with_a_live_permit() {
    let _ports = fixture_port_guard().await;
    let fixture = Fixture::new();
    let mut leases = fixture.open();
    leases.prepare(key(1), spec(), |_| {}).await.unwrap();
    let entry = leases.journal.exact(key(1)).unwrap();
    let scope = leases.journal.scope(&entry).unwrap();
    let file = fs::File::create(scope.root.join("test-screen.png")).unwrap();
    let encoder = png::Encoder::new(file, 32, 16);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&[40; 32 * 16])
        .unwrap();
    assert!(matches!(
        leases.capture_screenshot(key(1), Instant::now()).await,
        Err(EmulatorError::Ended)
    ));
    let until = Instant::now() + Duration::from_secs(5);
    assert!(matches!(
        leases.capture_screenshot(key(2), until).await,
        Err(EmulatorError::Conflict)
    ));
    let image = leases.capture_screenshot(key(1), until).await.unwrap();
    assert_eq!((image.width, image.height), (32, 16));
    assert!(image.png.starts_with(b"\x89PNG\r\n\x1a\n"));
    leases.reclaim(key(1), |_| {}).await.unwrap();
    assert!(matches!(
        leases.capture_screenshot(key(1), until).await,
        Err(EmulatorError::Ended)
    ));
    let calls = fs::read_to_string(scope.root.join("calls")).unwrap();
    assert_eq!(calls.matches("shot\n").count(), 1);
}

#[tokio::test]
async fn th137_lists_exact_installed_native_image_and_verified_profile_without_an_avd() {
    let fixture = Fixture::new();
    let leases = fixture.open();
    let abi = if cfg!(target_arch = "aarch64") {
        "arm64-v8a"
    } else {
        "x86_64"
    };
    let image = format!("system-images;android-36;google_apis;{abi}");
    let package = fixture.sdk.join(image.replace(';', "/"));
    fs::create_dir_all(&package).unwrap();
    fs::write(package.join("package.xml"), format!(
        r#"<sdk:sdk-repository xmlns:sdk="urn:example"><localPackage path="{image}"><revision><major>9</major></revision></localPackage></sdk:sdk-repository>"#,
    )).unwrap();
    let catalogue = leases.offers().await.unwrap();
    assert_eq!(
        catalogue.as_slice(),
        &[daemon_core::wire::AndroidEmulatorOffer {
            image,
            device_type: PROFILE.into()
        }]
    );
    let scope = leases.journal.offer_scope().unwrap();
    assert_eq!(fs::read_dir(scope.avds).unwrap().count(), 0);
}

#[tokio::test]
#[ignore = "requires an installed Android 36 ARM emulator and a local JDK"]
async fn th137_disposable_android_sdk_emulator_lifecycle() {
    let _ports = fixture_port_guard().await;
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
    let screenshot = if result.is_ok() {
        Some(
            leases
                .capture_screenshot(key(1), Instant::now() + Duration::from_secs(5))
                .await,
        )
    } else {
        None
    };
    let cleanup = leases.reclaim(key(1), |stage| eprintln!("{stage:?}")).await;
    assert_eq!(cleanup, Ok(()), "prepare returned {result:?}");
    assert_eq!(result, Ok(()));
    let screenshot = screenshot.unwrap().expect("trusted owned screen");
    assert!(screenshot.width.max(screenshot.height) <= 1280);
    assert!(screenshot.png.starts_with(b"\x89PNG\r\n\x1a\n"));
}
