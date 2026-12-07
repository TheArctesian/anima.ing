use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use std::time::Duration;
use tempfile::TempDir;
use tokio::time::Instant;

use super::*;

const RUNTIME: &str = "com.apple.CoreSimulator.SimRuntime.iOS-26-5";
const DEVICE_TYPE: &str = "com.apple.CoreSimulator.SimDeviceType.iPhone-17";
const LIMIT_ID: &str = "30a20d21-3995-4c07-9fe5-162da984f9d8";

struct Fixture {
    _dir: TempDir,
    home: Home,
    xcrun: PathBuf,
}

impl Fixture {
    fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::at(dir.path().join("records"));
        let xcrun = dir.path().join("xcrun");
        fs::write(&xcrun, include_str!("simulator-fixture.sh")).unwrap();
        fs::set_permissions(&xcrun, fs::Permissions::from_mode(0o700)).unwrap();
        Self {
            _dir: dir,
            home,
            xcrun,
        }
    }

    fn open(&self) -> SimulatorLeases {
        let store = Store::open(self.home.dir()).unwrap();
        let tool = Simctl::at(self.xcrun.clone(), store.device_set()).unwrap();
        SimulatorLeases { store, tool }
    }

    fn verbs(set: &Path) -> Vec<String> {
        fs::read_to_string(set.join("mutations"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

fn lease(generation: u32) -> LeaseGeneration {
    LeaseGeneration::new(
        Uuid::from_u128(0x1282),
        NonZeroU32::new(generation).unwrap(),
    )
    .unwrap()
}

fn spec() -> SimulatorSpec {
    SimulatorSpec::new(RUNTIME.into(), DEVICE_TYPE.into()).unwrap()
}

#[tokio::test]
async fn th136_exact_lease_replays_across_restart_and_reclaims_before_next_generation() {
    let fixture = Fixture::start();
    let mut sims = fixture.open();
    let mut stages = vec![];
    let first = sims
        .prepare(lease(1), spec(), |stage| stages.push(stage))
        .await
        .unwrap();
    assert_eq!(
        stages,
        [SimulatorStage::Provisioning, SimulatorStage::Booting]
    );
    assert_eq!(first.lease, lease(1));
    assert_eq!(
        sims.ready_device(lease(1)).await.unwrap().to_string(),
        LIMIT_ID
    );
    assert_eq!(
        sims.prepare(lease(2), spec(), |_| {}).await,
        Err(SimulatorError::Conflict)
    );
    assert!(matches!(
        SimulatorLeases::open(&fixture.home),
        Err(SimulatorError::Busy)
    ));
    drop(sims);

    let mut sims = fixture.open();
    assert_eq!(sims.prepare(lease(1), spec(), |_| {}).await.unwrap(), first);
    assert_eq!(
        Fixture::verbs(sims.device_set()),
        ["create", "bootstatus", "listapps"]
    );
    sims.reclaim(lease(1), |stage| stages.push(stage))
        .await
        .unwrap();
    sims.reclaim(lease(1), |_| panic!("finished reclaim reports no work"))
        .await
        .unwrap();
    assert_eq!(stages.last(), Some(&SimulatorStage::Reclaiming));
    assert_eq!(
        Fixture::verbs(sims.device_set()),
        ["create", "bootstatus", "listapps", "shutdown", "delete"]
    );
    assert_eq!(
        sims.prepare(lease(1), spec(), |_| {}).await,
        Err(SimulatorError::Ended)
    );

    assert_eq!(
        sims.prepare(lease(2), spec(), |_| {}).await.unwrap().lease,
        lease(2)
    );
    assert_eq!(
        sims.reclaim(lease(1), |_| {}).await,
        Err(SimulatorError::Conflict)
    );
    assert_eq!(
        sims.ready_device(lease(1)).await,
        Err(SimulatorError::Conflict)
    );
}

#[tokio::test]
async fn th136_two_boot_attempts_then_delete_and_no_reprepare() {
    let fixture = Fixture::start();
    let mut sims = fixture.open();
    fs::write(sims.device_set().join("fail-boot"), []).unwrap();
    assert_eq!(
        sims.prepare(lease(1), spec(), |_| {}).await,
        Err(SimulatorError::BootFailed)
    );
    assert_eq!(
        Fixture::verbs(sims.device_set()),
        ["create", "bootstatus", "bootstatus", "delete"]
    );
    assert_eq!(
        sims.prepare(lease(1), spec(), |_| {}).await,
        Err(SimulatorError::BootFailed)
    );
}

#[tokio::test]
async fn th136_lost_create_and_delete_answers_resume_the_original_owned_simulator() {
    let fixture = Fixture::start();
    let mut sims = fixture.open();
    fs::write(sims.device_set().join("lose-create"), []).unwrap();
    assert_eq!(
        sims.prepare(lease(1), spec(), |_| {}).await,
        Err(SimulatorError::Tool)
    );
    drop(sims);

    let mut sims = fixture.open();
    assert!(sims.prepare(lease(1), spec(), |_| {}).await.is_ok());
    fs::write(sims.device_set().join("lose-delete"), []).unwrap();
    sims.reclaim(lease(1), |_| {}).await.unwrap();
    assert_eq!(
        Fixture::verbs(sims.device_set()),
        ["create", "bootstatus", "listapps", "shutdown", "delete"]
    );
}

#[tokio::test]
async fn th136_foreign_or_renamed_simulator_is_never_booted_or_deleted() {
    let fixture = Fixture::start();
    let mut sims = fixture.open();
    assert_eq!(
        sims.reclaim(lease(1), |_| {}).await,
        Err(SimulatorError::Lease)
    );
    sims.prepare(lease(1), spec(), |_| {}).await.unwrap();
    fs::write(sims.device_set().join("name"), "Someone's simulator").unwrap();
    assert_eq!(
        sims.ready_device(lease(1)).await,
        Err(SimulatorError::Ownership)
    );
    assert_eq!(
        sims.reclaim(lease(1), |_| {}).await,
        Err(SimulatorError::Ownership)
    );
    assert_eq!(
        Fixture::verbs(sims.device_set()),
        ["create", "bootstatus", "listapps"]
    );
}

#[tokio::test]
async fn th136_failed_delete_keeps_a_fence_until_removal_is_observed() {
    let fixture = Fixture::start();
    let mut sims = fixture.open();
    sims.prepare(lease(1), spec(), |_| {}).await.unwrap();
    let fault = sims.device_set().join("fail-delete");
    fs::write(&fault, []).unwrap();
    assert_eq!(
        sims.reclaim(lease(1), |_| {}).await,
        Err(SimulatorError::Tool)
    );
    assert_eq!(
        sims.ready_device(lease(1)).await,
        Err(SimulatorError::Ended)
    );
    assert_eq!(
        sims.prepare(lease(2), spec(), |_| {}).await,
        Err(SimulatorError::Conflict)
    );
    fs::remove_file(fault).unwrap();
    drop(sims);
    let mut sims = fixture.open();
    assert_eq!(sims.resume_reclaims().await, [(lease(1), Ok(()))]);
    assert!(sims.prepare(lease(2), spec(), |_| {}).await.is_ok());
}

#[tokio::test]
async fn th136_release_persists_before_the_creation_outcome_can_be_observed() {
    let fixture = Fixture::start();
    let mut sims = fixture.open();
    fs::write(sims.device_set().join("defer-create"), []).unwrap();
    assert_eq!(
        sims.prepare(lease(1), spec(), |_| {}).await,
        Err(SimulatorError::Tool)
    );
    let pending = sims.store.entry(lease(1)).unwrap().unwrap();
    assert_eq!(
        sims.reclaim(lease(1), |_| {}).await,
        Err(SimulatorError::Unconfirmed)
    );
    drop(sims);

    let mut sims = fixture.open();
    fs::write(sims.device_set().join("name"), pending.name()).unwrap();
    fs::write(sims.device_set().join("power"), "Shutdown").unwrap();
    assert_eq!(
        sims.prepare(lease(1), spec(), |_| {}).await,
        Err(SimulatorError::Ended)
    );
    sims.reclaim(lease(1), |_| {}).await.unwrap();
    assert_eq!(Fixture::verbs(sims.device_set()), ["create", "delete"]);
}

#[tokio::test]
async fn th142_a_live_lease_can_capture_only_its_own_simulator() {
    let fixture = Fixture::start();
    let mut sims = fixture.open();
    sims.prepare(lease(1), spec(), |_| {}).await.unwrap();
    let file = fs::File::create(sims.device_set().join("test-screen.png")).unwrap();
    png::Encoder::new(file, 1281, 32)
        .write_header()
        .unwrap()
        .write_image_data(&vec![140; 1281 * 32])
        .unwrap();

    assert!(matches!(
        sims.capture_screenshot(lease(1), Instant::now()).await,
        Err(SimulatorError::Ended)
    ));
    let until = Instant::now() + Duration::from_secs(5);
    assert!(matches!(
        sims.capture_screenshot(lease(2), until).await,
        Err(SimulatorError::Conflict)
    ));
    let screenshot = sims.capture_screenshot(lease(1), until).await.unwrap();
    assert_eq!((screenshot.width, screenshot.height), (1280, 31));
    assert!(screenshot.png.starts_with(b"\x89PNG\r\n\x1a\n"));
    sims.reclaim(lease(1), |_| {}).await.unwrap();
    assert!(matches!(
        sims.capture_screenshot(lease(1), until).await,
        Err(SimulatorError::Ended)
    ));
    assert_eq!(
        Fixture::verbs(sims.device_set())
            .iter()
            .filter(|verb| verb.as_str() == "io")
            .count(),
        1
    );
}

#[tokio::test]
#[ignore = "requires an available local iOS runtime and disposable owned simulator set"]
async fn th136_disposable_xcode_simulator_lifecycle() {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().join("records"));
    let mut sims = SimulatorLeases::open(&home).unwrap();
    let catalogue = sims.inventory().await;
    let (Probe::Read(runtimes), Probe::Read(types)) =
        (catalogue.simulator_runtimes, catalogue.device_types)
    else {
        panic!("installed Xcode simulator catalogue is required");
    };
    let runtime = runtimes
        .entries
        .into_iter()
        .find(|item| item.available && item.identifier == RUNTIME)
        .unwrap();
    let device = types
        .entries
        .into_iter()
        .find(|item| item.identifier == DEVICE_TYPE)
        .unwrap();
    let spec = SimulatorSpec::new(runtime.identifier, device.identifier).unwrap();
    let result = sims.prepare(lease(1), spec, |_| {}).await;
    let screenshot = if result.is_ok() {
        Some(
            sims.capture_screenshot(lease(1), Instant::now() + Duration::from_secs(5))
                .await,
        )
    } else {
        None
    };
    let cleanup = sims.reclaim(lease(1), |_| {}).await;
    assert_eq!(cleanup, Ok(()));
    assert!(result.is_ok(), "{result:?}");
    let screenshot = screenshot
        .unwrap()
        .expect("live owned simulator screenshot");
    assert!(screenshot.width.max(screenshot.height) <= 1280);
    assert!(screenshot.png.starts_with(b"\x89PNG\r\n\x1a\n"));
}
