//! What the Hosting setup finds of the graphics processors of the machine (OD-HOST-125, task
//! H285): with one that a container can use, the setup writes "Graphics processors" on and
//! says so. `root` is `/` on a machine, and a folder in a test.

use std::path::Path;

/// The files of the NVIDIA container toolkit, through which the engine gives `gpus: all`.
const NVIDIA_TOOLKIT: [&str; 3] = [
    "usr/bin/nvidia-container-cli",
    "usr/bin/nvidia-container-runtime-hook",
    "usr/bin/nvidia-ctk",
];

/// The graphics processors that the setup found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// An NVIDIA driver and the NVIDIA container toolkit.
    Nvidia,
    /// An NVIDIA driver with no container toolkit: the engine cannot give `gpus: all`.
    NvidiaWithoutToolkit,
    /// The compute interface of AMD, `/dev/kfd`.
    Amd,
}

impl Found {
    /// Whether the setup writes "Graphics processors" on.
    #[must_use]
    pub const fn turns_on(self) -> bool {
        !matches!(self, Self::NvidiaWithoutToolkit)
    }

    /// The line that the setup prints.
    #[must_use]
    pub const fn line(self) -> &'static str {
        match self {
            Self::Nvidia => "NVIDIA GPU found: Graphics processors is on.",
            Self::NvidiaWithoutToolkit => {
                "NVIDIA GPU found, but not the NVIDIA Container Toolkit: Graphics processors is off."
            }
            Self::Amd => "AMD GPU found: Graphics processors is on.",
        }
    }
}

/// The graphics processors under `root`; NVIDIA comes before AMD.
#[must_use]
pub fn found(root: &Path) -> Option<Found> {
    let has = |path: &str| root.join(path).exists();
    if has("dev/nvidiactl") {
        return Some(if NVIDIA_TOOLKIT.into_iter().any(has) {
            Found::Nvidia
        } else {
            Found::NvidiaWithoutToolkit
        });
    }
    has("dev/kfd").then_some(Found::Amd)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{Found, found};

    fn machine(files: &[&str]) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("a folder");
        for file in files {
            let path = root.path().join(file);
            fs::create_dir_all(path.parent().expect("a parent")).expect("the folders");
            fs::write(path, "").expect("the file");
        }
        root
    }

    #[test]
    fn od_host_125_the_setup_turns_the_setting_on_only_for_a_gpu_that_a_container_can_use() {
        let found_in = |files: &[&str]| found(machine(files).path());
        let nvidia = found_in(&["dev/nvidiactl", "usr/bin/nvidia-ctk"]);
        assert_eq!(nvidia, Some(Found::Nvidia));
        let no_toolkit = found_in(&["dev/nvidiactl", "dev/kfd"]);
        assert_eq!(no_toolkit, Some(Found::NvidiaWithoutToolkit));
        assert_eq!(
            found_in(&["dev/kfd", "dev/dri/renderD128"]),
            Some(Found::Amd)
        );
        assert_eq!(found_in(&["dev/dri/renderD128"]), None);
        assert!(Found::Nvidia.turns_on() && Found::Amd.turns_on());
        assert!(!Found::NvidiaWithoutToolkit.turns_on());
    }
}
