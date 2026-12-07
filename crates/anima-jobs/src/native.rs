//! The native jobs of a Mac (task W4-mac; PRO-022 to PRO-024, PRO-064, PRO-066 to PRO-069; Section
//! 4.3 of the W2 record, R-467). The program runs as root under its launch daemon, and runs each job
//! as the build user, in a job folder below one fixed parent, under a sandbox profile that hides the
//! home folders of the people and the folder of the daemon. A rule of the firewall keeps the build
//! user on the public internet. At each end it ends each process of the build user and deletes the
//! job folder, the home folder and the temporary folders of the build user.

use std::{net::IpAddr, path::PathBuf};

use daemon_core::work::{native::Network, socket::Told};
use tokio::sync::Mutex;

pub mod attempt;
pub mod clean;
pub mod firewall;
pub mod limits;
pub mod probe;
pub mod program;
pub mod settings;
pub mod user;

/// What each attempt reads.
#[derive(Debug)]
pub struct Context {
    pub settings: settings::Settings,
    pub user: user::BuildUser,
    /// This program, which the probe and the end of the processes run as the build user.
    pub program: PathBuf,
    /// The folders that a job must not read: the home folder of the person of the daemon, and each
    /// folder of the settings.
    pub hidden: Vec<PathBuf>,
    /// The networks of [`firewall::blocked`] in the rules of the firewall now.
    pub loaded: Mutex<Option<Vec<Network>>>,
}

/// The program is ready when nothing of an earlier job is left, the build user is in no group of
/// the people, the rule of the firewall is in force, and a process of the build user can read no
/// hidden folder and reach no denied address, no address of the hub and no address of the Mac.
pub async fn ready(context: &Context, hub: &[IpAddr]) -> Told {
    let clean = clean::sweep(context).await;
    let blocked = firewall::blocked(hub).unwrap_or_default();
    let ready = clean
        && !blocked.is_empty()
        && !context.user.has_group_of_people().await
        && firewall::in_force_for(context, &blocked).await
        && probe::holds(context, &blocked).await;
    Told::Ready { ready, clean }
}
