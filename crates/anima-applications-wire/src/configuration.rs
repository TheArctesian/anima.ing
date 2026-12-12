//! The typed restart declaration of a settled managed configuration.

use std::fmt;

use serde::{Deserialize, Serialize};

/// An H89 proof fits in the existing terminal reply with room for the wrapper.
pub const MAX_BYTES: usize = 8 * 1024;
pub const MAX_SERVICES: usize = 32;

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    pub services: Vec<RestartDeclaration>,
}

// Both ends log ordinary outcomes. The private member never appears in those logs.
impl fmt::Debug for Projection {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("ConfigurationProjection")
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RestartDeclaration {
    pub service: String,
    pub restart_policy: Option<Policy>,
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Policy {
    pub mode: Mode,
    pub failure_limit: Option<String>,
}

#[derive(Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    No,
    Always,
    UnlessStopped,
    OnFailure,
}

impl Projection {
    /// The runtime and Hub use the same Compose service-name grammar.
    pub fn valid(&self, service_name: impl Fn(&str) -> bool) -> bool {
        (1..=MAX_SERVICES).contains(&self.services.len())
            && self.services.iter().all(|one| {
                service_name(&one.service) && one.restart_policy.as_ref().is_none_or(Policy::valid)
            })
            && self
                .services
                .windows(2)
                .all(|pair| pair[0].service < pair[1].service)
    }
}

impl Policy {
    fn valid(&self) -> bool {
        self.failure_limit.as_ref().is_none_or(|limit| {
            self.mode == Mode::OnFailure
                && limit.len() <= 20
                && limit
                    .parse::<u64>()
                    .is_ok_and(|value| value.to_string() == *limit)
        })
    }
}
