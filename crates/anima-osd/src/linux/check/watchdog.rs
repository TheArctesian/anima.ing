use super::{super::status::read_text, Finding, output, property};
use std::{io, path::Path};

const DEVICE_STATE: &str = "/sys/class/watchdog/watchdog0/state";

#[derive(Clone, Copy, Debug)]
enum Device {
    Armed,
    Idle,
    Missing,
    Unknown,
}

pub async fn check() -> Finding {
    let shown = output("systemctl", &["show", "--property=RuntimeWatchdogUSec"]).await;
    let interval = shown
        .as_deref()
        .ok()
        .and_then(|text| property(text, "RuntimeWatchdogUSec"));
    judge(interval, device(Path::new(DEVICE_STATE)))
}

fn device(state: &Path) -> Device {
    match read_text(state, 64).as_deref() {
        Ok("active") => Device::Armed,
        Ok("inactive") => Device::Idle,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            // The kernel can show the device without its state.
            match state.parent().map(Path::try_exists) {
                Some(Ok(false)) => Device::Missing,
                _ => Device::Unknown,
            }
        }
        Ok(_) | Err(_) => Device::Unknown,
    }
}

fn judge(interval: Option<&str>, device: Device) -> Finding {
    match (interval, device) {
        (_, Device::Missing) => Finding::problem(
            "This computer has no watchdog, so it cannot restart itself if it freezes. Look for a watchdog setting in its firmware; some computers do not have one.",
        ),
        (Some("0" | "infinity"), _) | (Some(_), Device::Idle) => Finding::problem(
            "The watchdog is off, so this computer cannot restart itself if it freezes. Restart this computer to turn it on.",
        ),
        (Some(interval), Device::Armed) if !interval.is_empty() => {
            Finding::ok("The watchdog is on. It restarts this computer if the system freezes.")
        }
        _ => Finding::unchecked("The state of the watchdog could not be read."),
    }
}

#[cfg(test)]
mod tests {
    use super::{super::State, Device, device, judge};
    use std::fs;

    #[test]
    fn only_an_armed_watchdog_is_ok() {
        for (interval, device, state) in [
            (Some("20s"), Device::Armed, State::Ok),
            (Some("20s"), Device::Idle, State::Problem),
            (Some("20s"), Device::Missing, State::Problem),
            (Some("0"), Device::Armed, State::Problem),
            (Some("infinity"), Device::Unknown, State::Problem),
            (Some("20s"), Device::Unknown, State::CouldNotCheck),
            (Some(""), Device::Armed, State::CouldNotCheck),
            (None, Device::Armed, State::CouldNotCheck),
        ] {
            assert_eq!(
                judge(interval, device).state,
                state,
                "{interval:?} {device:?}"
            );
        }
    }

    #[test]
    fn a_device_without_a_readable_state_is_unknown_and_not_missing() {
        let folder = tempfile::tempdir().unwrap();
        let state = folder.path().join("watchdog0/state");
        assert!(matches!(device(&state), Device::Missing));
        fs::create_dir(folder.path().join("watchdog0")).unwrap();
        assert!(matches!(device(&state), Device::Unknown));
        fs::write(&state, "active\n").unwrap();
        assert!(matches!(device(&state), Device::Armed));
    }
}
