//! The folders of this app. Each release channel has its own folder, so the device link of the nightly
//! is never the link of the stable app (R-NEW-nightlyapart). The folder of the stable app follows the
//! same rule as `Layout::for_user` of `anima-database`, and the local hub stays in it for each channel.

use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

/// The release channel of this app, from the identifier that it was built with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Channel {
    #[default]
    Stable,
    Nightly,
}

impl Channel {
    /// Each channel, in the order in which its enrolment of the daemon that they share wins: the
    /// nightly first (R-NEW-nightlyapart).
    pub const BY_PRECEDENCE: [Self; 2] = [Self::Nightly, Self::Stable];

    /// `deploy/bin/nightly-config` adds `.nightly` to the identifier of the stable app.
    pub fn of(identifier: &str) -> Self {
        if identifier.ends_with(".nightly") {
            Self::Nightly
        } else {
            Self::Stable
        }
    }

    /// The name that the folder, the unit and the daemon socket of the channel carry; none for stable.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Self::Stable => None,
            Self::Nightly => Some("nightly"),
        }
    }

    /// `stable` itself for the stable channel, else `stable`, `separator` and the name of the channel.
    pub fn named(self, stable: &str, separator: char) -> String {
        self.name().map_or_else(
            || stable.to_owned(),
            |name| format!("{stable}{separator}{name}"),
        )
    }
}

static THIS_APP: OnceLock<Channel> = OnceLock::new();

/// Once at the start, before a folder is read.
pub fn remember_channel(identifier: &str) {
    let _ = THIS_APP.set(Channel::of(identifier));
}

/// Stable until [`remember_channel`].
pub fn channel() -> Channel {
    THIS_APP.get().copied().unwrap_or_default()
}

pub fn application(
    macos: bool,
    home: &Path,
    xdg_data_home: Option<&Path>,
    channel: Channel,
) -> PathBuf {
    if macos {
        // As long as the stable name, so that each socket below it keeps the same 103 bytes (D-5).
        let name = match channel {
            Channel::Stable => "ing.anima.desktop",
            Channel::Nightly => "ing.anima.nightly",
        };
        return home.join("Library/Application Support").join(name);
    }
    xdg_data_home
        .filter(|folder| folder.is_absolute())
        .map_or_else(|| home.join(".local/share"), Path::to_path_buf)
        .join(channel.named("anima", '-'))
}

pub fn home() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os(if cfg!(windows) {
        "USERPROFILE"
    } else {
        "HOME"
    })?))
    .filter(|home| home.is_absolute())
}

pub fn of_channel(channel: Channel) -> Option<PathBuf> {
    if cfg!(windows) {
        return std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|path| path.join(channel.named("Anima", '-')));
    }
    let home = home()?;
    let xdg_data_home = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    Some(application(
        cfg!(target_os = "macos"),
        &home,
        xdg_data_home.as_deref(),
        channel,
    ))
}

/// The folder of this app's channel.
pub fn of_this_user() -> Option<PathBuf> {
    of_channel(channel())
}

/// The folder whose hub the local hub runs: the stable app's, for each channel.
pub fn of_the_local_hub() -> Option<PathBuf> {
    of_channel(Channel::Stable)
}

pub fn hub_root(application: &Path) -> PathBuf {
    application.join("hub")
}

#[cfg(all(test, unix))]
mod tests {
    use std::path::Path;

    use super::{Channel, application, hub_root};

    #[test]
    fn the_hub_root_is_where_the_local_hub_keeps_it() {
        let home = Path::new("/home/ada");
        let stable = Channel::Stable;

        assert_eq!(
            hub_root(&application(true, Path::new("/Users/ada"), None, stable)),
            Path::new("/Users/ada/Library/Application Support/ing.anima.desktop/hub")
        );
        assert_eq!(
            hub_root(&application(false, home, None, stable)),
            Path::new("/home/ada/.local/share/anima/hub")
        );
        assert_eq!(
            hub_root(&application(
                false,
                home,
                Some(Path::new("/data/ada")),
                stable
            )),
            Path::new("/data/ada/anima/hub")
        );
        // A relative XDG_DATA_HOME is not used, as the XDG rule says.
        assert_eq!(
            hub_root(&application(false, home, Some(Path::new("data")), stable)),
            Path::new("/home/ada/.local/share/anima/hub")
        );
    }

    #[test]
    fn r_new_nightlyapart_the_nightly_keeps_a_folder_of_its_own() {
        let nightly = Channel::Nightly;
        let mac = application(true, Path::new("/Users/ada"), None, nightly);
        assert_eq!(
            mac,
            Path::new("/Users/ada/Library/Application Support/ing.anima.nightly")
        );
        let stable = application(true, Path::new("/Users/ada"), None, Channel::Stable);
        assert_eq!(
            mac.as_os_str().len(),
            stable.as_os_str().len(),
            "a socket of the link below it has as many bytes as the stable one (D-5)"
        );
        assert_eq!(
            application(false, Path::new("/home/ada"), None, nightly),
            Path::new("/home/ada/.local/share/anima-nightly")
        );
        assert_eq!(
            application(
                false,
                Path::new("/home/ada"),
                Some(Path::new("/data/ada")),
                nightly
            ),
            Path::new("/data/ada/anima-nightly")
        );
    }

    /// The identifier of `tauri.conf.json` is the stable app's; the nightly build adds `.nightly` to it.
    #[test]
    fn r_new_nightlyapart_the_channel_is_read_from_the_identifier_of_the_build() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let stable = config["identifier"].as_str().unwrap();
        assert_eq!(Channel::of(stable), Channel::Stable);
        assert_eq!(Channel::of(&format!("{stable}.nightly")), Channel::Nightly);
    }
}
