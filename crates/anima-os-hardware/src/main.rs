//! `anima-os-hardware`: the hardware check of the installer and of each start (AOS-050).

use anima_os_hardware::{ProfileSet, compare, detect, display, pci};
use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

/// The file in which an installed system names its set of hardware profiles.
const INSTALLED: &str = "/etc/anima-hardware-profiles";

#[derive(Parser)]
#[command(about = "The GPU hardware profiles of this computer")]
struct Arguments {
    #[command(subcommand)]
    command: Operation,
    /// The sysfs folder of the PCI devices.
    #[arg(long, global = true, default_value = pci::DEVICES)]
    devices: PathBuf,
}

#[derive(Subcommand)]
enum Operation {
    /// Print the set of profiles that the hardware needs.
    Detect,
    /// Compare the installed set with the hardware and print the warnings.
    Check {
        #[arg(long, default_value = INSTALLED)]
        installed: PathBuf,
    },
    /// Print the kernel driver that the NVIDIA GPUs need; nothing without such a GPU.
    NvidiaModule,
    /// Print the X configuration that draws the desktop in this attempt of the start.
    Xorg {
        #[arg(long, default_value_t = 1)]
        attempt: usize,
        /// The sysfs folder of the graphics cards.
        #[arg(long, default_value = display::CARDS)]
        cards: PathBuf,
    },
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Pci(#[from] pci::Error),
    #[error("The installed set of hardware profiles could not be read: {0}")]
    Installed(std::io::Error),
    #[error("The graphics cards could not be read: {0}")]
    Cards(std::io::Error),
    #[error(transparent)]
    UnknownSet(#[from] anima_os_hardware::profiles::UnknownSet),
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    match run(&arguments) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &Arguments) -> Result<String, Error> {
    let devices = || pci::read(&arguments.devices);
    match &arguments.command {
        Operation::Detect => Ok(detect(&devices()?).json().to_string()),
        Operation::NvidiaModule => Ok(display::nvidia_module(&devices()?)
            .unwrap_or_default()
            .to_owned()),
        Operation::Xorg { attempt, cards } => {
            let cards = display::cards(cards).map_err(Error::Cards)?;
            Ok(display::configuration(&cards, *attempt))
        }
        Operation::Check { installed } => {
            let found = detect(&devices()?);
            let installed = installed_set(installed)?;
            let warnings = compare(&installed, &found);
            for warning in &warnings {
                eprintln!("warning {}: {}", warning.id(), warning.reason());
            }
            Ok(serde_json::json!({
                "installed": installed.to_string(),
                "found": found.json(),
                "warnings": warnings.iter().map(|warning| serde_json::json!({
                    "id": warning.id(),
                    "reason": warning.reason(),
                })).collect::<Vec<_>>(),
            })
            .to_string())
        }
    }
}

/// The set of the installed system. A system installed before the profiles has every profile.
fn installed_set(path: &std::path::Path) -> Result<ProfileSet, Error> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text.parse()?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(ProfileSet::every()),
        Err(error) => Err(Error::Installed(error)),
    }
}
