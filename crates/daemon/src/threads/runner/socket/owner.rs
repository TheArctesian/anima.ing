//! `AnimaOS`'s optional root-authenticated ingress inside an isolated workspace.
//! Managed local connections receive agent authority; ordinary host runners are unchanged.
//!
//! The runner and the agent's tools share uid 1000, so a socket file could be unlinked and bound
//! again by the agent (OS3-R16). The ingress is an abstract socket name instead: it has no file,
//! and the kernel refuses a second bind of the name while the runner holds it. The runner binds
//! it before it starts the holder or any agent, holds it for its whole life, and is the
//! container's main process, so the name is free only when the container ends. The runner is
//! also made not dumpable, so a process of the same uid cannot attach to it or take its listener.
use std::io;
use tokio::net::UnixListener;

/// The image's marker that selects the managed owner ingress; it is not the socket's address.
pub(super) const PATH: &str = "/run/anima/owner.sock";

pub(in crate::threads::runner) fn bind() -> io::Result<Option<UnixListener>> {
    let Some(marker) = std::env::var_os("ANIMA_MANAGED_OWNER_SOCKET") else {
        return Ok(None);
    };
    if marker != PATH || !cfg!(target_os = "linux") || rustix::process::getuid().as_raw() != 1000 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "invalid managed runner ingress",
        ));
    }
    guard_process()?;
    listen(agent_threads::managed::RUNNER_OWNER_NAME).map(Some)
}

/// Binds the abstract `name`; fails when any process of this network namespace holds it.
#[cfg(target_os = "linux")]
pub(super) fn listen(name: &str) -> io::Result<UnixListener> {
    use std::os::linux::net::SocketAddrExt as _;
    let address = std::os::unix::net::SocketAddr::from_abstract_name(name)?;
    let listener = std::os::unix::net::UnixListener::bind_addr(&address)?;
    listener.set_nonblocking(true)?;
    UnixListener::from_std(listener)
}

#[cfg(not(target_os = "linux"))]
pub(super) fn listen(_name: &str) -> io::Result<UnixListener> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "the managed runner ingress requires Linux",
    ))
}

/// No process of the runner's uid may trace the runner or copy its descriptors.
#[cfg(target_os = "linux")]
pub(super) fn guard_process() -> io::Result<()> {
    use rustix::process::{DumpableBehavior, set_dumpable_behavior};
    set_dumpable_behavior(DumpableBehavior::NotDumpable).map_err(io::Error::from)
}

#[cfg(not(target_os = "linux"))]
pub(super) fn guard_process() -> io::Result<()> {
    Ok(())
}
