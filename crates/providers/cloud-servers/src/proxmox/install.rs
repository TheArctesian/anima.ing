//! The install through the QEMU guest agent, which runs a program as root in the guest.

use serde::Deserialize;
use zeroize::Zeroizing;

use super::Proxmox;
use crate::{Method, ProviderError};

/// Proxmox takes no more as the input of a program.
const MOST_BYTES: usize = 65_536;

/// Puts its input in a file for root only and runs `$1` with that file in the background. systemd
/// runs it when it is there: the guest agent then can restart without an end of the install, and
/// the name of the unit stops a second install at the same time.
const START: &str = r#"umask 077
file=$(mktemp /root/.anima-install.XXXXXX) && cat > "$file" && chmod 700 "$file" || exit 1
if command -v systemd-run > /dev/null 2>&1; then
  systemd-run --quiet --collect --no-block --unit=anima-install --setenv=HOME=/root \
    /bin/sh -c "$1" sh "$file" || rm -f "$file"
else
  setsid /bin/sh -c "$1" sh "$file" < /dev/null > /dev/null 2>&1 &
fi"#;

/// cloud-init sets the network and holds the package manager until it is done. A system without
/// cloud-init goes on at once.
const RUN: &str = r#"timeout 900 cloud-init status --wait > /dev/null 2>&1; "$1"; code=$?; rm -f "$1"; exit $code"#;

#[derive(Deserialize)]
struct Program {
    #[serde(rename = "pid")]
    _pid: u64,
}

impl Proxmox<'_> {
    pub(super) async fn start_install(
        &self,
        id: &str,
        script: &Zeroizing<String>,
    ) -> Result<(), ProviderError> {
        if script.len() > MOST_BYTES {
            return Err(ProviderError::Refused(
                "The install is too long for the guest agent.".to_owned(),
            ));
        }
        let path = format!("{}/agent/exec", self.path_of(id).await?);
        let form = [
            ("command", "/bin/sh"),
            ("command", "-c"),
            ("command", START),
            ("command", "sh"),
            ("command", RUN),
            ("input-data", script.as_str()),
        ];
        let started = self.api.change::<Program>(Method::Post, &path, &form);
        match started.await {
            Ok(_) => Ok(()),
            // Its words can repeat the input, which has the one-use code (LOG-007).
            Err(ProviderError::Refused(_)) => Err(ProviderError::Refused(
                "The guest agent did not start the install.".to_owned(),
            )),
            Err(error) => Err(error),
        }
    }
}
