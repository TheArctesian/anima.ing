//! The programs of the newest stable release for a new Linux server, from the release record that
//! the updater key signed (ROL-004, ROL-010). The release host is not trusted: a record with a
//! wrong signature, version or target gives nothing.

use release_record::{
    Expected, MAX_RECORD_BYTES, Program, RECORD_FILE, SIGNATURE_FILE, Target, Version, check,
};

use super::{
    Error,
    first_boot::INSTALL_SCRIPT,
    providers::{Call, Caller, Method},
};
use crate::fleet::rollout::release::public_key;

const NO_ANSWER: &str =
    "The Anima.ing release host did not answer, so nothing was made. Try again later.";
const NOT_SIGNED: &str = "The Anima.ing release is not signed as it must be, so nothing was made.";
const DIFFERENT_SCRIPT: &str = "This hub and the newest Anima.ing release have different install \
                                scripts. Update the hub, or try again after the next release.";

/// What the install script pins (HM-T33).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Programs {
    pub version: String,
    pub link_sha256: String,
    pub daemon_sha256: String,
}

#[derive(serde::Deserialize)]
struct Latest {
    version: String,
}

/// The newest release at `origin`.
pub(super) async fn newest(caller: &dyn Caller, origin: &str) -> Result<Programs, Error> {
    let host = format!("{}/linux-x86_64", origin.trim_end_matches('/'));
    let latest = fetched(caller, format!("{host}/latest.json")).await?;
    let latest: Latest =
        serde_json::from_slice(&latest).map_err(|_| Error::Unavailable(NO_ANSWER))?;
    // Parsed before it is a part of an address or of a script.
    let version: Version = (latest.version.parse()).map_err(|_| Error::Unavailable(NO_ANSWER))?;
    let record = fetched(caller, format!("{host}/{version}/{RECORD_FILE}")).await?;
    let signature = fetched(caller, format!("{host}/{version}/{SIGNATURE_FILE}")).await?;
    programs(&record, &signature, version).ok_or(Error::Unavailable(NOT_SIGNED))
}

/// Whether the release at `origin` has the install script that this hub knows. The record does not
/// sign the script, so an address of it is of use only with the SHA-256 of the hub's own copy.
pub(super) async fn check_script(
    caller: &dyn Caller,
    (origin, programs): (&str, &Programs),
) -> Result<(), Error> {
    let origin = origin.trim_end_matches('/');
    let version = &programs.version;
    let script = fetched(
        caller,
        format!("{origin}/install/{version}/anima-install.sh"),
    )
    .await?;
    if script == INSTALL_SCRIPT.as_bytes() {
        Ok(())
    } else {
        Err(Error::Unavailable(DIFFERENT_SCRIPT))
    }
}

fn programs(record: &[u8], signature: &[u8], version: Version) -> Option<Programs> {
    let public = public_key().ok()?;
    let signature = std::str::from_utf8(signature).ok()?;
    let sha256 = |program| {
        let expected = Expected {
            version,
            target: Target::LinuxX8664,
            program,
        };
        let checked = check(record, signature, &public, expected).ok()?;
        Some(checked.file.sha256)
    };
    Some(Programs {
        version: version.to_string(),
        link_sha256: sha256(Program::Link)?,
        daemon_sha256: sha256(Program::Daemon)?,
    })
}

async fn fetched(caller: &dyn Caller, url: String) -> Result<Vec<u8>, Error> {
    let answer = (caller.send(Call::new(Method::Get, url)).await)
        .map_err(|_| Error::Unavailable(NO_ANSWER))?;
    if answer.status == 200 && answer.body.len() <= MAX_RECORD_BYTES {
        Ok(answer.body)
    } else {
        Err(Error::Unavailable(NO_ANSWER))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &[u8] = include_bytes!("tests/record-0.8.42.json");
    const SIGNATURE: &[u8] = include_bytes!("tests/record-0.8.42.json.sig");

    #[test]
    fn rol_010_a_published_record_gives_both_programs() {
        let found = programs(RECORD, SIGNATURE, "0.8.42".parse().unwrap()).unwrap();
        assert!(found.link_sha256.starts_with("f478b8bf"));
        assert!(found.daemon_sha256.starts_with("ebd2e918"));
    }

    #[test]
    fn rol_010_a_changed_record_or_another_version_gives_nothing() {
        let changed = String::from_utf8_lossy(RECORD).replace("f478b8bf", "00000000");
        let version = "0.8.42".parse().unwrap();
        assert_eq!(programs(changed.as_bytes(), SIGNATURE, version), None);
        let other = "0.8.41".parse().unwrap();
        assert_eq!(programs(RECORD, SIGNATURE, other), None);
    }
}
