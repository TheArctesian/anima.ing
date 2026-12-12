//! The settings of the public names of applications (HOST-046, task H21). Each is off or empty
//! by default: no deploy opens the interface of the proxy by accident.

use std::{collections::BTreeMap, net::IpAddr, ops::RangeInclusive, path::PathBuf};

mod certificates;

use super::{Error, paths::optional_socket};
use crate::fleet::targets::public_unicast;

pub use self::certificates::Certificates;

/// The Unix socket of the one interface of the proxy process; unset: not served.
const SOCKET: &str = "ANIMA_ROUTES_SOCKET";
/// The user ID of the proxy process: the one peer that the socket answers. Needed with
/// [`SOCKET`] (SF-329).
const PROXY_UID: &str = "ANIMA_ROUTES_PROXY_UID";
/// Comma-separated domains that hold a cookie of a hub: no name at or below them.
const COOKIE_DOMAINS: &str = "ANIMA_ROUTES_COOKIE_DOMAINS";
/// The public address of a hub that a person hosts: a name proves itself by resolving to it.
const PUBLIC_ADDRESS: &str = "ANIMA_ROUTES_PUBLIC_ADDRESS";
/// The explicit operator-approved public proof namespace and external resolver for H111.
const CHECK_NAMESPACE: &str = "ANIMA_ROUTES_CHECK_PUBLIC_NAMESPACE";
const CHECK_RESOLVER: &str = "ANIMA_ROUTES_CHECK_PUBLIC_RESOLVER";

/// The public streams at one time on one link.
const STREAMS_PER_LINK: &str = "ANIMA_ROUTES_STREAMS_PER_LINK";
const STREAMS_DEFAULT: usize = 32;
/// The streams of the routes of one device at one time, each route together; below
/// [`STREAMS_PER_LINK`], so the routes leave room for the sessions (SF-327).
const STREAMS_PER_DEVICE: &str = "ANIMA_ROUTES_STREAMS_PER_DEVICE";
const STREAMS_PER_DEVICE_DEFAULT: usize = 16;
/// The ports of the hub that streams may listen on, as `first-last`, both 1024 or more; unset:
/// no stream (HOST-050, task H40).
const STREAM_PORTS: &str = "ANIMA_ROUTES_STREAM_PORTS";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Routes {
    pub socket: Option<PathBuf>,
    pub proxy_uid: Option<u32>,
    pub cookie_domains: Vec<String>,
    pub public_address: Option<IpAddr>,
    pub streams_per_link: usize,
    pub streams_per_device: usize,
    pub stream_ports: Option<RangeInclusive<u16>>,
    /// The ACME directory and the DNS zone of the certificates; `None`: not configured.
    pub certificates: Option<Certificates>,
    pub(crate) check_dns: Option<RouteCheckDns>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RouteCheckDns {
    pub(crate) namespace: String,
    pub(crate) resolver: IpAddr,
}

fn check_dns(env: &BTreeMap<String, String>) -> Option<RouteCheckDns> {
    let namespace = env
        .get(CHECK_NAMESPACE)?
        .trim()
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let resolver: IpAddr = env.get(CHECK_RESOLVER)?.trim().parse().ok()?;
    if namespace.is_empty() || resolver != resolver.to_canonical() || !public_unicast(resolver) {
        return None;
    }
    Some(RouteCheckDns {
        namespace,
        resolver,
    })
}

/// # Errors
/// [`Error::Routes`] for a malformed value or a socket with no user ID of the proxy; the path
/// errors for the socket.
pub(super) fn from_env(env: &BTreeMap<String, String>) -> Result<Routes, Error> {
    let cookie_domains = env.get(COOKIE_DOMAINS).map_or_else(Vec::new, |text| {
        text.split(',')
            .map(|domain| domain.trim().trim_end_matches('.').to_ascii_lowercase())
            .filter(|domain| !domain.is_empty())
            .collect()
    });
    let public_address = match env.get(PUBLIC_ADDRESS).map(String::as_str) {
        None | Some("") => None,
        Some(text) => Some(text.parse().map_err(|_| Error::Routes {
            variable: PUBLIC_ADDRESS,
        })?),
    };
    let streams_per_link = limit(env, STREAMS_PER_LINK, STREAMS_DEFAULT)?;
    let streams_per_device = limit(env, STREAMS_PER_DEVICE, STREAMS_PER_DEVICE_DEFAULT)?;
    if streams_per_device >= streams_per_link {
        return Err(Error::Routes {
            variable: STREAMS_PER_DEVICE,
        });
    }
    let socket = optional_socket(env, SOCKET)?;
    let proxy_uid = match env.get(PROXY_UID).map(String::as_str) {
        None | Some("") => None,
        Some(text) => Some(text.parse().map_err(|_| Error::Routes {
            variable: PROXY_UID,
        })?),
    };
    if socket.is_some() && proxy_uid.is_none() {
        return Err(Error::Routes {
            variable: PROXY_UID,
        });
    }
    Ok(Routes {
        stream_ports: stream_ports(env)?,
        certificates: certificates::from_env(env)?,
        check_dns: check_dns(env),
        socket,
        proxy_uid,
        cookie_domains,
        public_address,
        streams_per_link,
        streams_per_device,
    })
}

fn limit(
    env: &BTreeMap<String, String>,
    variable: &'static str,
    default: usize,
) -> Result<usize, Error> {
    match env.get(variable).map(String::as_str) {
        None | Some("") => Ok(default),
        Some(text) => text
            .parse()
            .ok()
            .filter(|limit| *limit > 0)
            .ok_or(Error::Routes { variable }),
    }
}

fn stream_ports(env: &BTreeMap<String, String>) -> Result<Option<RangeInclusive<u16>>, Error> {
    let refused = Error::Routes {
        variable: STREAM_PORTS,
    };
    let Some(text) = env.get(STREAM_PORTS).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    let (first, last) = text.split_once('-').ok_or(Error::Routes {
        variable: STREAM_PORTS,
    })?;
    match (first.trim().parse::<u16>(), last.trim().parse::<u16>()) {
        (Ok(first), Ok(last)) if 1024 <= first && first <= last => Ok(Some(first..=last)),
        _ => Err(refused),
    }
}

/// The settings of the routes (HOST-050, task H40; SF-327).
#[cfg(test)]
mod tests {
    use super::super::{from_env, tests::env};

    #[test]
    fn the_ports_of_streams_are_off_by_default_and_never_below_1024() {
        assert_eq!(from_env(&env(&[])).unwrap().routes.stream_ports, None);
        let set = from_env(&env(&[("ANIMA_ROUTES_STREAM_PORTS", "20000-20999")])).unwrap();
        assert_eq!(set.routes.stream_ports, Some(20_000..=20_999));
        for refused in ["993-2000", "21000-20000", "20000", "a-b"] {
            assert!(
                from_env(&env(&[("ANIMA_ROUTES_STREAM_PORTS", refused)])).is_err(),
                "{refused}"
            );
        }
    }

    #[test]
    fn the_streams_of_one_device_stay_below_the_streams_of_its_link() {
        let routes = from_env(&env(&[])).unwrap().routes;
        assert_eq!(
            (routes.streams_per_device, routes.streams_per_link),
            (16, 32)
        );
        for (device, link) in [("32", "32"), ("40", "32"), ("0", "32")] {
            let pairs = [
                ("ANIMA_ROUTES_STREAMS_PER_DEVICE", device),
                ("ANIMA_ROUTES_STREAMS_PER_LINK", link),
            ];
            assert!(from_env(&env(&pairs)).is_err(), "{device} of {link}");
        }
    }
}
