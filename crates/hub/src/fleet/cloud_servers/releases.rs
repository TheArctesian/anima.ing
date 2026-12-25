//! The programs of the newest stable release for a new Linux server, from the release record that
//! the updater key signed (ROL-004, ROL-010). The release host is not trusted: a record with a
//! wrong signature, version or target gives nothing.

use release_record::{
    Expected, HOSTING_FOLDER, MAX_RECORD_BYTES, Program, RECORD_FILE, SIGNATURE_FILE, Target,
    Version, check,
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
    /// `None` for a release of before these programs.
    pub hosting: Option<Hosting>,
}

/// The programs that host applications, which the daemon runs from beside its own program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Hosting {
    pub applications_sha256: String,
    pub settings_sha256: String,
}

impl Programs {
    /// The options of the install script for the hosting programs, with a space before each. The
    /// user `anima` of a server has no administrator rights, so its run asks for no setup:
    /// [`Self::host_options`] is the run of root after it.
    pub fn hosting_options(&self) -> String {
        self.hosting.as_ref().map_or_else(String::new, |hosting| {
            format!(
                " --applications-sha256 {} --hosting-settings-sha256 {} --no-hosting",
                hosting.applications_sha256, hosting.settings_sha256
            )
        })
    }

    /// The options of the install script with which root turns hosting on for the user `anima`.
    pub fn host_options(&self) -> Option<String> {
        let hosting = self.hosting.as_ref()?;
        Some(format!(
            "--host-for anima --daemon-sha256 {} --applications-sha256 {} --hosting-settings-sha256 {}",
            self.daemon_sha256, hosting.applications_sha256, hosting.settings_sha256
        ))
    }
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
    let folder = format!("{host}/{version}");
    let record = fetched(caller, format!("{folder}/{RECORD_FILE}")).await?;
    let signature = fetched(caller, format!("{folder}/{SIGNATURE_FILE}")).await?;
    let found = programs(&record, &signature, version).ok_or(Error::Unavailable(NOT_SIGNED))?;
    Ok(Programs {
        hosting: newest_hosting(caller, &folder, version).await?,
        ..found
    })
}

/// The hosting programs of the release in `folder`, or `None` when it has no record of them.
async fn newest_hosting(
    caller: &dyn Caller,
    folder: &str,
    version: Version,
) -> Result<Option<Hosting>, Error> {
    let folder = format!("{folder}/{HOSTING_FOLDER}");
    let Some(record) = found(caller, format!("{folder}/{RECORD_FILE}")).await? else {
        return Ok(None);
    };
    let signature = fetched(caller, format!("{folder}/{SIGNATURE_FILE}")).await?;
    hosting(&record, &signature, version)
        .map(Some)
        .ok_or(Error::Unavailable(NOT_SIGNED))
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
    let sha256 = |program| sha256(record, signature, (version, program));
    Some(Programs {
        version: version.to_string(),
        link_sha256: sha256(Program::Link)?,
        daemon_sha256: sha256(Program::Daemon)?,
        hosting: None,
    })
}

fn hosting(record: &[u8], signature: &[u8], version: Version) -> Option<Hosting> {
    let sha256 = |program| sha256(record, signature, (version, program));
    Some(Hosting {
        applications_sha256: sha256(Program::Applications)?,
        settings_sha256: sha256(Program::HostingSettings)?,
    })
}

/// The SHA-256 of the program, when the updater key signed `record` for this version.
fn sha256(
    record: &[u8],
    signature: &[u8],
    (version, program): (Version, Program),
) -> Option<String> {
    let public = public_key().ok()?;
    let signature = std::str::from_utf8(signature).ok()?;
    let expected = Expected {
        version,
        target: Target::LinuxX8664,
        program,
    };
    let checked = check(record, signature, &public, expected).ok()?;
    Some(checked.file.sha256)
}

async fn fetched(caller: &dyn Caller, url: String) -> Result<Vec<u8>, Error> {
    (found(caller, url).await?).ok_or(Error::Unavailable(NO_ANSWER))
}

/// The file at `url`, or `None` when the release host says that it has none.
async fn found(caller: &dyn Caller, url: String) -> Result<Option<Vec<u8>>, Error> {
    let answer = (caller.send(Call::new(Method::Get, url)).await)
        .map_err(|_| Error::Unavailable(NO_ANSWER))?;
    match answer.status {
        404 => Ok(None),
        200 if answer.body.len() <= MAX_RECORD_BYTES => Ok(Some(answer.body)),
        _ => Err(Error::Unavailable(NO_ANSWER)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::cloud_servers::providers::{Answer, Unreachable};

    const RECORD: &[u8] = include_bytes!("tests/record-0.8.42.json");
    const SIGNATURE: &[u8] = include_bytes!("tests/record-0.8.42.json.sig");

    #[test]
    fn rol_010_a_published_record_gives_both_programs() {
        let found = programs(RECORD, SIGNATURE, "0.8.42".parse().unwrap()).unwrap();
        assert!(found.link_sha256.starts_with("f478b8bf"));
        assert!(found.daemon_sha256.starts_with("ebd2e918"));
    }

    #[test]
    fn rol_013_the_record_of_the_daemon_is_not_taken_for_the_one_of_the_hosting_programs() {
        assert_eq!(hosting(RECORD, SIGNATURE, "0.8.42".parse().unwrap()), None);
    }

    /// The release host of 0.8.42, with `hosting` as its answer for the hosting record.
    struct Host {
        hosting: u16,
    }

    #[async_trait::async_trait]
    impl Caller for Host {
        async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
            let (status, body) = if call.url.contains("/hosting/") {
                (self.hosting, RECORD)
            } else if call.url.ends_with("latest.json") {
                (200, &br#"{"version":"0.8.42"}"#[..])
            } else if call.url.ends_with(SIGNATURE_FILE) {
                (200, SIGNATURE)
            } else {
                (200, RECORD)
            };
            Ok(Answer {
                status,
                body: body.to_vec(),
            })
        }

        fn now(&self) -> chrono::DateTime<chrono::Utc> {
            chrono::DateTime::UNIX_EPOCH
        }
    }

    #[tokio::test]
    async fn a_release_of_before_the_hosting_programs_still_gives_the_other_two() {
        let found = newest(&Host { hosting: 404 }, "https://releases.example.test")
            .await
            .unwrap();
        assert_eq!(found.hosting, None);
        assert_eq!(found.hosting_options(), "");
        assert!(found.link_sha256.starts_with("f478b8bf"));
    }

    #[tokio::test]
    async fn a_hosting_record_that_does_not_come_or_does_not_check_stops() {
        for hosting in [200, 500] {
            let found = newest(&Host { hosting }, "https://releases.example.test").await;
            assert!(found.is_err(), "{hosting}");
        }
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
