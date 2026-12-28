//! The Docker program that the SSH account of a device reaches, and whether it may use the
//! system engine (HOST-001, CHK-012).

use std::time::Duration;

use super::{CommandOutput, FixedCommand, LinkError, SshLink};
use crate::fleet::devices::{Device, OperatingSystem};

/// The exit status of `docker` when it cannot use the engine.
const REFUSED_STATUS: u32 = 1;

/// Keep the SSH account's selected CLI and context. Docker Desktop need not install
/// a system symlink, and noninteractive SSH does not load the login profile.
pub(crate) fn cli(os: OperatingSystem) -> FixedCommand {
    if os == OperatingSystem::Macos {
        FixedCommand::new(
            r#"export PATH="$PATH:/Applications/Docker.app/Contents/Resources/bin:$HOME/.docker/bin"; docker"#,
        )
    } else {
        FixedCommand::new("docker")
    }
}

/// H348. Only the system engine of Anima OS has the fixed inventory readers.
/// A selected context, an older image or direct socket access keeps the usual CLI.
pub(crate) fn inventory(device: &Device, query: &'static str) -> FixedCommand {
    if is_anima_os(device) {
        FixedCommand::new(concat!(
            "if test -x /run/current-system/sw/bin/anima-inventory && ",
            "test -S /var/run/docker.sock && test ! -w /var/run/docker.sock && ",
            r#"test -z "$DOCKER_HOST$DOCKER_CONTEXT$DOCKER_CONFIG" && "#,
            r#"test "$(docker context show)" = default; then exec /run/current-system/sw/bin/anima-inventory"#,
        ))
        .arg(query)
        .arg("; fi; docker")
    } else {
        cli(device.os)
    }
}

/// Whether a failed Docker read has its reason in the socket of Anima OS, which the SSH account
/// may not write. Only a failed read on Anima OS runs a command.
///
/// # Errors
/// The [`LinkError`] of the command that tests the socket.
pub(crate) async fn socket_restricted(
    link: &mut SshLink,
    device: &Device,
    failed: &CommandOutput,
    limit: Duration,
) -> Result<bool, LinkError> {
    if failed.exit_status != Some(REFUSED_STATUS) || !is_anima_os(device) {
        return Ok(false);
    }
    let probe = FixedCommand::new("test -S /var/run/docker.sock && test ! -w /var/run/docker.sock");
    Ok(link.run(&probe, limit).await?.exit_status == Some(0))
}

fn is_anima_os(device: &Device) -> bool {
    device
        .distribution
        .as_ref()
        .is_some_and(|distribution| distribution.as_str() == "anima")
}
