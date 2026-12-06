//! The native jobs of a Mac (task W4-mac; PRO-022 to PRO-024, PRO-064, PRO-066 to PRO-069; Section
//! 4.3 of the W2 record, R-467). The program runs as root under its launch daemon, and runs each job
//! as the build user, in a job folder below one fixed parent, under a sandbox profile that hides the
//! home folders of the people and the folder of the daemon. A rule of the firewall keeps the build
//! user on the public internet. At each end it ends each process of the build user and deletes the
//! job folder, the home folder and the temporary folders of the build user.

use std::{net::IpAddr, path::PathBuf};

use daemon_core::work::socket::Told;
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
    /// The addresses of the hub in the rules of the firewall now.
    pub loaded: Mutex<Option<Vec<IpAddr>>>,
}

/// The program is ready when nothing of an earlier job is left, the build user is not an
/// administrator, the rule of the firewall is in force, and a process of the build user can read
/// no hidden folder and reach no denied address.
pub async fn ready(context: &Context, hub: &[IpAddr]) -> Told {
    let clean = clean::sweep(context).await;
    let ready = clean
        && !context.user.is_admin().await
        && firewall::in_force_for(context, hub).await
        && probe::holds(context, hub).await;
    Told::Ready { ready, clean }
}
