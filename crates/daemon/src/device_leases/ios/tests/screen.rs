use std::time::Duration;

use tokio::time::Instant;

use super::*;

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
    let staging = sims.store.screenshot_staging().unwrap().to_owned();
    assert_eq!(fs::read_dir(&staging).unwrap().count(), 0);
    let abandoned = staging.join("interrupted");
    fs::create_dir(&abandoned).unwrap();
    fs::write(abandoned.join("screen.png"), &screenshot.png).unwrap();
    assert!(matches!(
        SimulatorLeases::open(&fixture.home),
        Err(SimulatorError::Busy)
    ));
    assert!(abandoned.is_dir());
    drop(sims);
    let mut sims = fixture.open();
    assert_eq!(fs::read_dir(&staging).unwrap().count(), 0);
    assert!(sims.device_set().join("test-screen.png").is_file());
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
