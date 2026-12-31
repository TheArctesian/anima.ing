//! Puts the microphone program in a folder of this user. macOS counts a program inside the bundle of Anima as a part of
//! Anima, which has no microphone right, and refuses it (voice-control-plan.md, Section 10).

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::error::VoiceError;
use crate::{
    carried::{DevFolders, programs_folder},
    daemon::{placement::place, this_user},
};

pub(super) const APP: &str = "AnimaMicrophone.app";
/// Each file of the application: its signature covers the other two.
pub(super) const FILES: [&str; 3] = [
    "Contents/Info.plist",
    "Contents/MacOS/anima-microphone",
    "Contents/_CodeSignature/CodeResources",
];

pub(super) fn carried(executable: &Path, release: bool, dev: &DevFolders) -> Option<PathBuf> {
    let programs = programs_folder(executable, release, dev)?;
    let folder = if release {
        programs.parent()?.join("Resources/microphone")
    } else {
        programs
    };
    Some(folder.join(APP)).filter(|app| app.is_dir())
}

pub(super) fn same(from: &Path, to: &Path) -> bool {
    FILES.iter().all(|file| {
        fs::read(from.join(file))
            .ok()
            .zip(fs::read(to.join(file)).ok())
            .is_some_and(|(from, to)| from == to)
    })
}

/// Copies beside the old one first, so a failure leaves the old one whole.
pub(super) fn copy(from: &Path, to: &Path) -> io::Result<()> {
    let draft = to.with_extension("new");
    let clear = |folder: &Path| match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    };
    clear(&draft)?;
    for file in FILES {
        place(&from.join(file), &draft.join(file), this_user())
            .map_err(|_| io::Error::other("a file of the microphone program was not placed"))?;
    }
    clear(to)?;
    fs::rename(draft, to)
}

/// The folder of the microphone program, which only this user can read.
pub fn folder(application: &Path) -> io::Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt as _;
    let folder = application.join("microphone");
    fs::create_dir_all(&folder)?;
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700))?;
    Ok(folder)
}

/// The application to start, the same as the one that this build carries.
///
/// # Errors
/// [`VoiceError`] when this build has none, or the copy fails.
pub fn here(folder: &Path) -> Result<PathBuf, VoiceError> {
    let source = std::env::current_exe()
        .ok()
        .and_then(|executable| {
            carried(
                &executable,
                !cfg!(debug_assertions),
                &DevFolders::of_this_run(),
            )
        })
        .ok_or(VoiceError::NoMicrophoneProgram)?;
    let placed = folder.join(APP);
    if !same(&source, &placed) {
        copy(&source, &placed).map_err(|_| VoiceError::MicrophoneProgram)?;
    }
    Ok(placed)
}
