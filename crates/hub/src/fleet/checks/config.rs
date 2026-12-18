//! Typed check configuration and its stored JSON form (CHK-009).
//!
//! The `config` column stores the serde form without its tag, which the `type` column holds.
//! Secrets are never part of this JSON: see [`HttpSecrets`] and [`SnmpSecrets`].

mod http;
mod rules;
mod secrets;
mod snmp;

use std::{net::IpAddr, time::Duration};

use serde::{Deserialize, Serialize};

pub use http::{HttpAuth, HttpConfig, HttpHeader, HttpMethod, StatusRange};
pub use rules::{ConfigError, Reason, is_secret_header};
pub use secrets::{HttpCredentials, HttpInput, HttpSecrets};
pub use snmp::{
    OID_ARCS_MAX, SnmpConfig, SnmpCredentials, SnmpInput, SnmpSecrets, SnmpVersion, oid_arcs,
};

/// The fixed database identifier of a check type (CHK-009).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckType {
    Icmp,
    Tcp,
    Tls,
    Http,
    Dns,
    Push,
    Group,
    Docker,
    Systemd,
    Snmp,
    TailscalePing,
    DomainExpiry,
    /// The update of a daemon that can update itself; the hub makes, reports and removes it
    /// (ROL-031, ROL-050, R-908 item 1).
    Update,
}

impl CheckType {
    /// The id stored in the database. Never change an existing value.
    #[must_use]
    pub const fn as_sql(self) -> &'static str {
        match self {
            Self::Icmp => "icmp",
            Self::Tcp => "tcp",
            Self::Tls => "tls",
            Self::Http => "http",
            Self::Dns => "dns",
            Self::Push => "push",
            Self::Group => "group",
            Self::Docker => "docker",
            Self::Systemd => "systemd",
            Self::Snmp => "snmp",
            Self::TailscalePing => "tailscale_ping",
            Self::DomainExpiry => "domain_expiry",
            Self::Update => "update",
        }
    }

    #[must_use]
    pub fn from_sql(id: &str) -> Option<Self> {
        Some(match id {
            "icmp" => Self::Icmp,
            "tcp" => Self::Tcp,
            "tls" => Self::Tls,
            "http" => Self::Http,
            "dns" => Self::Dns,
            "push" => Self::Push,
            "group" => Self::Group,
            "docker" => Self::Docker,
            "systemd" => Self::Systemd,
            "snmp" => Self::Snmp,
            "tailscale_ping" => Self::TailscalePing,
            "domain_expiry" => Self::DomainExpiry,
            "update" => Self::Update,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum IpVersion {
    #[default]
    V4,
    V6,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum DnsRecordType {
    #[default]
    A,
    Aaaa,
    Cname,
    Mx,
    Ns,
    Txt,
    Srv,
    Ptr,
}

const fn icmp_timeout_ms() -> u32 {
    2000
}
const fn network_timeout_ms() -> u32 {
    5000
}
/// The time limit of a check that lists the containers or units of a device.
pub(crate) const LISTING_TIMEOUT_MS: u32 = 10_000;

const fn listing_timeout_ms() -> u32 {
    LISTING_TIMEOUT_MS
}
const fn tls_port() -> u16 {
    443
}
const fn rdap_timeout_ms() -> u32 {
    10_000
}
const fn warn_days() -> u32 {
    30
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum CheckConfig {
    Icmp {
        #[serde(default = "icmp_timeout_ms")]
        timeout_ms: u32,
        #[serde(default)]
        ip_version: IpVersion,
    },
    Tcp {
        port: u16,
        #[serde(default = "network_timeout_ms")]
        timeout_ms: u32,
    },
    Tls {
        #[serde(default = "tls_port")]
        port: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        server_name: Option<String>,
        #[serde(default = "network_timeout_ms")]
        timeout_ms: u32,
    },
    Http(HttpConfig),
    Dns {
        name: String,
        #[serde(default)]
        record_type: DnsRecordType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resolver: Option<IpAddr>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected: Option<String>,
    },
    /// The device calls the hub; nothing is probed.
    Push,
    /// Status comes from the children; nothing is probed.
    Group,
    /// A container of the device, read through the SSH link (D-3).
    Docker {
        container: String,
        #[serde(default = "listing_timeout_ms")]
        timeout_ms: u32,
    },
    /// A systemd unit of the device, read through the SSH link (D-3).
    Systemd {
        unit: String,
        #[serde(default = "listing_timeout_ms")]
        timeout_ms: u32,
    },
    /// One OID of the device, read over UDP (D-5).
    Snmp(SnmpConfig),
    /// A disco ping through the `LocalAPI` proxy; the target defaults to the device host (D-4).
    TailscalePing {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
        #[serde(default = "network_timeout_ms")]
        timeout_ms: u32,
    },
    /// A domain's registration over RDAP: Degraded below `warn_days` days left, Down after it
    /// expires (spec 6.4, D-29).
    DomainExpiry {
        domain: String,
        #[serde(default = "warn_days")]
        warn_days: u32,
        #[serde(default = "rdap_timeout_ms")]
        timeout_ms: u32,
    },
    /// Down when the daemon rolled back or a rollout stopped at its machine, Up at its next passed
    /// update or when the operator continues; no probe runs it (R-908 item 1).
    Update,
}

impl CheckConfig {
    #[must_use]
    pub const fn kind(&self) -> CheckType {
        match self {
            Self::Icmp { .. } => CheckType::Icmp,
            Self::Tcp { .. } => CheckType::Tcp,
            Self::Tls { .. } => CheckType::Tls,
            Self::Http(_) => CheckType::Http,
            Self::Dns { .. } => CheckType::Dns,
            Self::Push => CheckType::Push,
            Self::Group => CheckType::Group,
            Self::Docker { .. } => CheckType::Docker,
            Self::Systemd { .. } => CheckType::Systemd,
            Self::Snmp(_) => CheckType::Snmp,
            Self::TailscalePing { .. } => CheckType::TailscalePing,
            Self::DomainExpiry { .. } => CheckType::DomainExpiry,
            Self::Update => CheckType::Update,
        }
    }

    #[must_use]
    pub fn timeout(&self) -> Duration {
        let ms = match self {
            Self::Icmp { timeout_ms, .. }
            | Self::Tcp { timeout_ms, .. }
            | Self::Tls { timeout_ms, .. }
            | Self::Docker { timeout_ms, .. }
            | Self::Systemd { timeout_ms, .. }
            | Self::TailscalePing { timeout_ms, .. }
            | Self::DomainExpiry { timeout_ms, .. } => *timeout_ms,
            Self::Http(http) => http.timeout_ms,
            Self::Snmp(snmp) => snmp.timeout_ms,
            Self::Dns { .. } | Self::Push | Self::Group | Self::Update => network_timeout_ms(),
        };
        Duration::from_millis(u64::from(ms))
    }

    /// Checks every field; the error names the field and never repeats its value.
    ///
    /// # Errors
    /// The first refused field.
    pub fn validate(&self) -> Result<(), ConfigError> {
        match self {
            Self::Icmp { timeout_ms, .. } => rules::timeout("timeoutMs", *timeout_ms),
            Self::Tcp { port, timeout_ms } => {
                rules::port("port", *port)?;
                rules::timeout("timeoutMs", *timeout_ms)
            }
            Self::Tls {
                port,
                server_name,
                timeout_ms,
            } => {
                rules::port("port", *port)?;
                rules::timeout("timeoutMs", *timeout_ms)?;
                server_name
                    .as_deref()
                    .map_or(Ok(()), |name| rules::dns_name("serverName", name, false))
            }
            Self::Http(http) => http.validate(),
            Self::Snmp(snmp) => snmp.validate(),
            Self::Dns { name, expected, .. } => {
                rules::dns_name("name", name, true)?;
                expected
                    .as_deref()
                    .map_or(Ok(()), |text| rules::max_len("expected", text, 1024))
            }
            Self::Docker {
                container,
                timeout_ms,
            } => {
                rules::container_name("container", container)?;
                rules::timeout("timeoutMs", *timeout_ms)
            }
            Self::Systemd { unit, timeout_ms } => {
                rules::unit_name("unit", unit)?;
                rules::timeout("timeoutMs", *timeout_ms)
            }
            Self::TailscalePing { target, timeout_ms } => {
                target
                    .as_deref()
                    .map_or(Ok(()), |host| rules::host("target", host))?;
                rules::timeout("timeoutMs", *timeout_ms)
            }
            Self::DomainExpiry {
                domain,
                warn_days,
                timeout_ms,
            } => {
                rules::registered_domain("domain", domain)?;
                rules::warn_days("warnDays", *warn_days)?;
                rules::timeout("timeoutMs", *timeout_ms)
            }
            Self::Push | Self::Group | Self::Update => Ok(()),
        }
    }
}
