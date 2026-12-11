//! The settings of the certificates of the routes (Section 12.5, task H22): the ACME directory
//! and the DNS zone at Cloudflare for the challenge `DNS-01`. Off by default: with no token file,
//! the issuer of the hub answers "not configured". This holds only the path of the token file;
//! the hub reads the token at start (SEC-004).

use std::{collections::BTreeMap, path::PathBuf};

use super::super::{Error, paths::optional_path};

/// The ACME directory; unset: Let's Encrypt. Set the staging directory for a first test.
const DIRECTORY: &str = "ANIMA_ROUTES_ACME_DIRECTORY";
const LETS_ENCRYPT: &str = "https://acme-v02.api.letsencrypt.org/directory";
/// The file of the Cloudflare API token (a Docker secret): `Zone.DNS` edit on one zone only.
const TOKEN_FILE: &str = "ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE";
/// The identifier of that zone at Cloudflare: 32 hex digits.
const ZONE_ID: &str = "ANIMA_ROUTES_CLOUDFLARE_ZONE_ID";
/// The domain of that zone, for example `example.com`. Only names at or below it get a
/// certificate.
const DNS_ZONE: &str = "ANIMA_ROUTES_DNS_ZONE";

/// Where the hub asks for certificates and where it writes the records of the challenges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificates {
    pub directory: String,
    pub token_file: PathBuf,
    pub zone_id: String,
    pub zone: String,
}

/// # Errors
/// [`Error::Routes`] for a token file that is not absolute, a missing zone identifier or zone
/// with a token file, or a directory that is not `https`.
pub(in crate::config) fn from_env(
    env: &BTreeMap<String, String>,
) -> Result<Option<Certificates>, Error> {
    let Some(token_file) = optional_path(env, TOKEN_FILE) else {
        return Ok(None);
    };
    if !token_file.is_absolute() {
        return Err(Error::Routes {
            variable: TOKEN_FILE,
        });
    }
    let zone_id = required(env, ZONE_ID)?;
    if zone_id.len() != 32 || !zone_id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::Routes { variable: ZONE_ID });
    }
    let zone = required(env, DNS_ZONE)?
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let directory = env
        .get(DIRECTORY)
        .filter(|text| !text.is_empty())
        .map_or(LETS_ENCRYPT, String::as_str);
    if !directory.starts_with("https://") {
        return Err(Error::Routes {
            variable: DIRECTORY,
        });
    }
    Ok(Some(Certificates {
        directory: directory.to_owned(),
        token_file,
        zone_id,
        zone,
    }))
}

fn required(env: &BTreeMap<String, String>, variable: &'static str) -> Result<String, Error> {
    env.get(variable)
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .ok_or(Error::Routes { variable })
}

/// The settings of the certificates (task H22).
#[cfg(test)]
mod tests {
    use super::super::super::{from_env, tests::env};

    const ALL: [(&str, &str); 3] = [
        (
            "ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE",
            "/run/secrets/cloudflare_dns_token",
        ),
        (
            "ANIMA_ROUTES_CLOUDFLARE_ZONE_ID",
            "0123456789abcdef0123456789abcdef",
        ),
        ("ANIMA_ROUTES_DNS_ZONE", "Apps.Example.com."),
    ];

    #[test]
    fn host_038_no_token_file_means_no_certificates() {
        assert_eq!(from_env(&env(&[])).unwrap().routes.certificates, None);
    }

    #[test]
    fn host_038_a_token_file_needs_the_zone_and_defaults_to_lets_encrypt() {
        let set = from_env(&env(&ALL)).unwrap().routes.certificates.unwrap();
        assert_eq!(set.zone, "apps.example.com");
        assert_eq!(
            set.directory,
            "https://acme-v02.api.letsencrypt.org/directory"
        );
        for left_out in 1..ALL.len() {
            let pairs: Vec<_> = ALL
                .iter()
                .enumerate()
                .filter(|(at, _)| *at != left_out)
                .map(|(_, pair)| *pair)
                .collect();
            assert!(from_env(&env(&pairs)).is_err(), "{pairs:?}");
        }
    }

    #[test]
    fn host_038_refuses_a_relative_token_file_a_bad_zone_and_a_plain_directory() {
        let refused = [
            ("ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE", "secrets/token"),
            ("ANIMA_ROUTES_CLOUDFLARE_ZONE_ID", "not-a-zone"),
            ("ANIMA_ROUTES_ACME_DIRECTORY", "http://acme.test/directory"),
        ];
        for change in refused {
            let mut pairs = ALL.to_vec();
            pairs.retain(|(name, _)| *name != change.0);
            pairs.push(change);
            assert!(from_env(&env(&pairs)).is_err(), "{change:?}");
        }
    }
}
