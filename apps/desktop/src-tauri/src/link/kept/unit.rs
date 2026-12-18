//! The unit of the user that keeps the link of this app's channel, as `anima-link unit` installs,
//! shows and removes it (HMD-058, R-764). No rule of the unit is here: `link/unit` has them.

use std::{ffi::OsString, fs, path::Path, time::Duration};

use tauri_plugin_log::log;

use super::{ASK_LIMIT, Kept, ask};
use crate::carried::run::{Invocation, run};
use crate::link::{LinkError, printed};
use crate::user_folders::Channel;

/// `unit install` runs up to three steps of 30 s each, one of them twice.
const UNIT_LIMIT: Duration = Duration::from_secs(150);

/// The last arguments of `anima-link unit`, which name the unit of `channel`.
fn channel_args(channel: Channel) -> impl Iterator<Item = &'static str> {
    channel
        .name()
        .into_iter()
        .flat_map(|name| ["-channel", name])
}

impl Kept {
    fn unit(&self, verb: &'static str) -> Vec<&'static str> {
        ["unit", verb]
            .into_iter()
            .chain(channel_args(self.channel))
            .collect()
    }

    pub fn install(&self) -> Result<(), LinkError> {
        let folder = self.folder.to_str().ok_or(LinkError::Folder)?;
        let listen = format!("127.0.0.1:{}", self.port);
        let mut args = vec!["unit", "install", "-state", folder, "-listen", &listen];
        if let Some(socket) = self.daemon_socket.as_deref().and_then(Path::to_str) {
            args.extend(["-daemon-socket", socket]);
        }
        // A push, not `extend`: each `&'static str` then takes the shorter life of `listen`.
        for arg in channel_args(self.channel) {
            args.push(arg);
        }
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let args: Vec<&OsString> = args.iter().collect();
        let invocation = Invocation {
            program: &self.program,
            args: &args,
            env: &self.env,
            limit: UNIT_LIMIT,
        };
        run(&invocation).map(drop).map_err(|cause| {
            // The first line of the link's refusal names a folder or a value, never a secret.
            log::warn!("`anima-link unit install` did not install the unit: {cause}");
            LinkError::Failed
        })
    }

    pub fn remove(&self) -> Result<(), LinkError> {
        ask(self, &self.unit("remove"), UNIT_LIMIT)
            .map(drop)
            .ok_or(LinkError::Failed)
    }

    /// The unit's file and label are the same for each copy of the app of one channel, so a unit of a
    /// different folder is never changed or removed from here.
    pub fn keeps_this_folder(&self) -> bool {
        let Some(folder) = self.folder.to_str() else {
            return false;
        };
        ask(self, &self.unit("show"), ASK_LIMIT)
            .and_then(|shown| printed::unit_file(&shown))
            .and_then(|file| fs::read_to_string(file).ok())
            .is_some_and(|unit| printed::unit_runs_folder(&unit, folder))
    }

    /// Each removal by the app has its line in the log.
    pub fn remove_because(&self, reason: &'static str) -> Result<(), LinkError> {
        let result = self.remove();
        match &result {
            Ok(()) => log::warn!("the unit of the device link was removed: {reason}"),
            Err(_) => log::warn!("the unit of the device link was not removed ({reason})"),
        }
        result
    }
}

/// Retire only the previous Stable unit verified to serve the old enrollment. Keep all its files.
pub(in crate::link) fn retire_stable(program: &Path) -> Result<(), LinkError> {
    let application = crate::user_folders::of_channel(Channel::Stable).ok_or(LinkError::NoHome)?;
    let folder = crate::link::LinkFolders::below(&application).device;
    if !folder.is_dir() {
        return Ok(());
    }
    let old = Kept {
        program: program.to_owned(),
        folder,
        port: 0,
        daemon_socket: None,
        env: super::environment(|name| std::env::var_os(name)),
        channel: Channel::Stable,
    };
    if old.keeps_this_folder() {
        old.remove_because("Nightly enrollment takes precedence")?;
    }
    Ok(())
}
