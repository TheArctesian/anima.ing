//! Inventory evidence for a pending private route. It never authorizes serving.

use std::{collections::BTreeSet, net::IpAddr};

use async_graphql::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    fleet::{credentials::Vault, devices, targets::AddressPolicy},
    ids::{ApplicationId, DeviceId},
    work::containers::{self, Container, ContainerState, Reach, graphql::managed},
};

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct PortObservation {
    pub(super) container_id: String,
    pub(super) bindings: BTreeSet<IpAddr>,
    pub(super) target_ip: IpAddr,
}

impl PortObservation {
    pub(super) fn includes(&self, origin: IpAddr) -> bool {
        let origin = origin.to_canonical();
        self.bindings.iter().any(|binding| {
            let binding = binding.to_canonical();
            binding == origin || (binding.is_unspecified() && binding.is_ipv4() == origin.is_ipv4())
        })
    }
}

pub(super) async fn observe(
    ctx: &Context<'_>,
    (application, device, port): (ApplicationId, DeviceId, u16),
    now: DateTime<Utc>,
) -> Result<(devices::Device, PortObservation)> {
    let db = pool(ctx)?;
    let before = device_record(db, device).await?;
    let reach = Reach {
        db,
        vault: schema_dependency::<Vault>(ctx)?,
        policy: schema_dependency::<AddressPolicy>(ctx)?,
    };
    let (mut rows, target_ip) = containers::list_with_target(reach, &before, now)
        .await
        .map_err(|_| {
            coded(
                "The machine's Docker ports could not be read.",
                ErrorCode::Unavailable,
            )
        })?;
    managed::mark(db, device, &mut rows).await?;
    let found = pick(&rows, application, port, target_ip)?;
    let after = device_record(db, device).await?;
    if before.updated_at != after.updated_at {
        return Err(super::changed());
    }
    Ok((after, found))
}

async fn device_record(db: &sqlx::PgPool, device: DeviceId) -> Result<devices::Device> {
    devices::get(db, device).await.map_err(|error| match error {
        devices::Error::NotFound(_) => coded("That machine is unavailable.", ErrorCode::NotFound),
        error => internal(error),
    })
}

fn pick(
    rows: &[Container],
    application: ApplicationId,
    port: u16,
    target_ip: IpAddr,
) -> Result<PortObservation> {
    let mut matching = rows.iter().filter_map(|row| {
        let bindings: BTreeSet<_> = row
            .ports
            .iter()
            .filter_map(|text| published_ip(text, port))
            .collect();
        (!bindings.is_empty()).then_some((row, bindings))
    });
    let (row, mut bindings) = matching.next().ok_or_else(no_port)?;
    bindings.retain(|ip| !ip.is_loopback());
    if matching.next().is_some()
        || bindings.is_empty()
        || row.state != ContainerState::Running
        || row.managed_application_id.map(ApplicationId::from) != Some(application)
    {
        return Err(no_port());
    }
    let observation = PortObservation {
        container_id: row.id.clone(),
        bindings,
        target_ip: target_ip.to_canonical(),
    };
    if !observation.includes(observation.target_ip) {
        return Err(no_port());
    }
    Ok(observation)
}

fn published_ip(text: &str, requested: u16) -> Option<IpAddr> {
    let (host, container) = text.split_once("->")?;
    container
        .strip_suffix("/tcp")?
        .parse::<u16>()
        .ok()
        .filter(|port| *port > 0)?;
    let (address, port) = host.rsplit_once(':')?;
    if port.parse::<u16>().ok()? != requested {
        return None;
    }
    let address = address
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(address);
    Some(address.parse::<IpAddr>().ok()?.to_canonical())
}

fn no_port() -> async_graphql::Error {
    coded(
        "The managed application has no unique observed published TCP port on that machine.",
        ErrorCode::Conflict,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::work::containers::Health;

    fn container(application: ApplicationId, ports: &[&str]) -> Container {
        Container {
            id: "a".repeat(64),
            actions_available: false,
            managed_application_id: Some(application.into()),
            name: "photos".to_owned(),
            image: String::new(),
            state: ContainerState::Running,
            status: String::new(),
            health: Health::None,
            ports: ports.iter().map(ToString::to_string).collect(),
            created_at: None,
            compose_project: None,
            compose_service: None,
            compose_working_dir: None,
            compose_files: vec![],
            project_state: None,
            compose_adopted: None,
            adopted_working_dir: None,
            adopted_files: vec![],
        }
    }

    #[test]
    fn h109_requires_unique_running_managed_publisher_and_exact_address_family() {
        let app = ApplicationId::from(uuid::Uuid::now_v7());
        let other = ApplicationId::from(uuid::Uuid::now_v7());
        let exact = container(app, &["0.0.0.0:3000->8080/tcp", "[::]:3000->8080/tcp"]);
        let loopback = container(other, &["127.0.0.1:3000->8080/tcp"]);
        assert!(
            pick(
                &[exact.clone(), loopback],
                app,
                3000,
                "10.10.0.21".parse().unwrap()
            )
            .is_err()
        );
        assert!(
            pick(
                std::slice::from_ref(&exact),
                other,
                3000,
                "10.10.0.21".parse().unwrap()
            )
            .is_err()
        );
        assert!(
            pick(
                std::slice::from_ref(&exact),
                app,
                8080,
                "10.10.0.21".parse().unwrap()
            )
            .is_err()
        );
        let picked = pick(&[exact], app, 3000, "10.10.0.21".parse().unwrap()).unwrap();
        assert!(picked.includes("10.10.0.21".parse().unwrap()));
        assert!(picked.includes("2001:db8::1".parse().unwrap()));

        let exact = container(app, &["10.10.0.21:3000->8080/tcp"]);
        let picked = pick(&[exact], app, 3000, "10.10.0.21".parse().unwrap()).unwrap();
        assert!(picked.includes("10.10.0.21".parse().unwrap()));
        assert!(!picked.includes("10.10.0.22".parse().unwrap()));
        assert!(!picked.includes("2001:db8::1".parse().unwrap()));
    }

    #[test]
    fn h109_exposed_udp_reserved_syntax_and_stopped_rows_supply_no_evidence() {
        let app = ApplicationId::from(uuid::Uuid::now_v7());
        for port in [
            "3000/tcp",
            "0.0.0.0:3000->80/udp",
            "localhost:3000->80/tcp",
            "[::1]:3000->80/tcp",
            "0.0.0.0:3000->0/tcp",
        ] {
            assert!(
                pick(
                    &[container(app, &[port])],
                    app,
                    3000,
                    "10.10.0.21".parse().unwrap()
                )
                .is_err(),
                "{port}"
            );
        }
        let mut stopped = container(app, &["0.0.0.0:3000->80/tcp"]);
        stopped.state = ContainerState::Exited;
        assert!(pick(&[stopped], app, 3000, "10.10.0.21".parse().unwrap()).is_err());
    }
}
