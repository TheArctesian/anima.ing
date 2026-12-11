//! The settings of the certificates of the routes (Section 12.5, task H22): the ACME directory
//! and the DNS zone at Cloudflare that the hub writes the challenges `DNS-01` in. Off by default:
//! with no token file, the issuer of the hub answers "not configured". This holds only the path of
//! the token file; the hub reads the token at start (SEC-004).
//!
//! The zone is either the zone of the names (`ANIMA_ROUTES_DNS_ZONE`) or a zone of the challenges
//! that holds nothing else (`ANIMA_ROUTES_ACME_CHALLENGE_ZONE`), into which the `CNAME` of
//! `_acme-challenge.<name>` points (R-NEW-h22poolzone): never both. A zone that holds the public
//! name of the hub is refused unless the operator says so (SF-NEW-h22zonetoken).

use std::{collections::BTreeMap, path::PathBuf};

use reqwest::Url;

use super::super::{Error, PUBLIC_ORIGIN, PUBLIC_ORIGIN_DEFAULT, paths::optional_path};

/// The ACME directory; unset: Let's Encrypt. Set the staging directory for a first test.
const DIRECTORY: &str = "ANIMA_ROUTES_ACME_DIRECTORY";
const LETS_ENCRYPT: &str = "https://acme-v02.api.letsencrypt.org/directory";
/// The file of the Cloudflare API token (a Docker secret): `Zone.DNS` edit on the one zone that
/// the hub writes, never the token of the certificate of the hub.
const TOKEN_FILE: &str = "ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE";
/// The identifier at Cloudflare of the zone of the names: 32 hex digits.
const ZONE_ID: &str = "ANIMA_ROUTES_CLOUDFLARE_ZONE_ID";
/// The domain of the zone of the names, for example `example.com`. Only names at or below it get
/// a certificate.
const DNS_ZONE: &str = "ANIMA_ROUTES_DNS_ZONE";
/// The domain of a zone of the challenges that only this hub writes; any proven name whose
/// `_acme-challenge` is a `CNAME` below it gets a certificate.
const CHALLENGE_ZONE: &str = "ANIMA_ROUTES_ACME_CHALLENGE_ZONE";
/// The identifier at Cloudflare of that zone: 32 hex digits.
const CHALLENGE_ZONE_ID: &str = "ANIMA_ROUTES_ACME_CHALLENGE_ZONE_ID";
/// `true` lets the hub write in a zone that holds its own public name.
const HOLDS_HUB: &str = "ANIMA_ROUTES_DNS_ZONE_HOLDS_HUB";

/// Where the hub asks for certificates and where it writes the records of the challenges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificates {
    pub directory: String,
    pub token_file: PathBuf,
    /// The zone that the hub writes: its identifier at Cloudflare and its domain.
    pub zone_id: String,
    pub zone: String,
    /// Whether that zone is a zone of the challenges, reached through a `CNAME` of each name.
    pub delegated: bool,
}

/// # Errors
/// [`Error::Routes`] for a token file that is not absolute, a zone that is missing, given twice
/// or not valid, or a directory that is not `https`; [`Error::ZoneHoldsHub`] for a zone that
/// holds the public name of the hub with no `ANIMA_ROUTES_DNS_ZONE_HOLDS_HUB=true`.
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
    let (zone_id, zone, delegated) = written_zone(env)?;
    if holds_hub(env, &zone) && given(env, HOLDS_HUB).as_deref() != Some("true") {
        return Err(Error::ZoneHoldsHub {
            variable: if delegated { CHALLENGE_ZONE } else { DNS_ZONE },
            override_variable: HOLDS_HUB,
        });
    }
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
        delegated,
    }))
}

/// The zone the hub writes: the zone of the challenges when it is given, else the zone of the
/// names. The two together are refused: the hub holds a token for one zone only.
fn written_zone(env: &BTreeMap<String, String>) -> Result<(String, String, bool), Error> {
    let delegated = given(env, CHALLENGE_ZONE).is_some();
    if delegated && given(env, ZONE_ID).is_some() {
        return Err(Error::Routes { variable: ZONE_ID });
    }
    let (id_variable, zone_variable) = if delegated {
        (CHALLENGE_ZONE_ID, CHALLENGE_ZONE)
    } else {
        (ZONE_ID, DNS_ZONE)
    };
    let zone_id = given(env, id_variable).ok_or(Error::Routes {
        variable: id_variable,
    })?;
    if zone_id.len() != 32 || !zone_id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::Routes {
            variable: id_variable,
        });
    }
    let zone = given(env, zone_variable)
        .map(|zone| zone.trim_end_matches('.').to_ascii_lowercase())
        .filter(|zone| !zone.is_empty())
        .ok_or(Error::Routes {
            variable: zone_variable,
        })?;
    Ok((zone_id, zone, delegated))
}

/// Whether the public name of the hub is `zone` or below it.
fn holds_hub(env: &BTreeMap<String, String>, zone: &str) -> bool {
    let origin = given(env, PUBLIC_ORIGIN).unwrap_or_else(|| PUBLIC_ORIGIN_DEFAULT.to_owned());
    let Some(host) = Url::parse(&origin)
        .ok()
        .and_then(|url| url.host_str().map(str::to_ascii_lowercase))
    else {
        return false;
    };
    host == zone || host.ends_with(&format!(".{zone}"))
}

/// The trimmed value of `variable`, when it is set and not empty.
fn given(env: &BTreeMap<String, String>, variable: &str) -> Option<String> {
    env.get(variable)
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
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
        assert!(!set.delegated);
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

    #[test]
    fn host_038_a_challenge_zone_is_the_one_zone_the_hub_writes() {
        let delegated = [
            ALL[0],
            (
                "ANIMA_ROUTES_ACME_CHALLENGE_ZONE",
                "Hub-7.Acme.Example.net.",
            ),
            (
                "ANIMA_ROUTES_ACME_CHALLENGE_ZONE_ID",
                "fedcba9876543210fedcba9876543210",
            ),
        ];
        let set = from_env(&env(&delegated))
            .unwrap()
            .routes
            .certificates
            .unwrap();
        assert!(set.delegated);
        assert_eq!(set.zone, "hub-7.acme.example.net");
        assert_eq!(set.zone_id, "fedcba9876543210fedcba9876543210");

        let mut both = delegated.to_vec();
        both.push(ALL[1]);
        assert!(from_env(&env(&both)).is_err(), "a token for two zones");
        let no_id = &delegated[..2];
        assert!(
            from_env(&env(no_id)).is_err(),
            "a challenge zone needs its identifier"
        );
    }

    #[test]
    fn host_038_a_zone_that_holds_the_name_of_the_hub_needs_the_word_of_the_operator() {
        let mut pairs = ALL.to_vec();
        pairs.push(("ANIMA_PUBLIC_ORIGIN", "https://hub.apps.example.com"));
        let refused = from_env(&env(&pairs)).unwrap_err().to_string();
        assert!(refused.contains("ANIMA_ROUTES_DNS_ZONE"), "{refused}");
        assert!(
            refused.contains("ANIMA_ROUTES_DNS_ZONE_HOLDS_HUB=true"),
            "{refused}"
        );

        pairs.push(("ANIMA_ROUTES_DNS_ZONE_HOLDS_HUB", "true"));
        assert!(
            from_env(&env(&pairs))
                .unwrap()
                .routes
                .certificates
                .is_some()
        );

        let default_origin = [ALL[0], ALL[1], ("ANIMA_ROUTES_DNS_ZONE", "anima.ing")];
        assert!(
            from_env(&env(&default_origin)).is_err(),
            "the default name of the hub"
        );
    }
}
