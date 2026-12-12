//! The check and the web interface entries of an installed application (HOST-008, R-212): read
//! from its Compose file at the queue, added when its apply is done.

use chrono::{DateTime, Utc};
use compose_rules::published::{Port, Published};
use daemon_core::wire::{ApplicationApply, CatalogueOverrideApply, WorkType};
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::super::{
    Error, Job,
    store::{application_files, history::binding},
};
use crate::{
    fleet::{
        checks, devices,
        web_interfaces::{self, OpenIn, WebInterfaceInput},
    },
    ids::{DeviceId, JobId},
};

/// Keeps what the file publishes with the queued job.
pub(in crate::work::jobs) async fn keep(
    conn: &mut PgConnection,
    job: JobId,
    published: &Published,
) -> Result<(), Error> {
    let ports = published.ports.iter().map(stored).collect();
    application_files::insert_watch(conn, job, (&published.services, Value::Array(ports))).await
}

fn stored(port: &Port) -> Value {
    json!({
        "service": port.service,
        "published": port.published,
        "address": port.address.map(|address| address.to_string()),
    })
}

/// After a done apply: a Docker check for the first container of each service, and an entry
/// for each port past the machine. What the device already has is kept as it is.
///
/// # Errors
/// `Database`, or `Watched` when a check or an entry cannot be added.
pub(in crate::work::jobs) async fn add(
    conn: &mut PgConnection,
    job: &Job,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let Some(device) = job.asked.machine else {
        return Ok(());
    };
    let application = application(job.asked.work_type, &job.asked.parameters)?;
    if !binding::installed(conn, job, (application, device)).await? {
        return Ok(());
    }
    let Some((services, ports)) = application_files::watch(conn, job.id).await? else {
        return Ok(());
    };
    let project = project(application);
    for service in &services {
        checks::containers::add_container_check(conn, device, &container(&project, service))
            .await
            .map_err(|error| Error::Watched(Box::new(error)))?;
    }
    let entries = ports.as_array().map_or(&[][..], Vec::as_slice);
    if !entries.is_empty() {
        add_entries(conn, device, entries, now).await?;
    }
    Ok(())
}

fn application(kind: WorkType, parameters: &Value) -> Result<uuid::Uuid, Error> {
    if kind == WorkType::CatalogueOverrideApply {
        let input: CatalogueOverrideApply =
            serde_json::from_value(parameters.clone()).map_err(|_| Error::Unreadable)?;
        if !input.sound() {
            return Err(Error::Unreadable);
        }
        return Ok(input.application);
    }
    let input: ApplicationApply =
        serde_json::from_value(parameters.clone()).map_err(|_| Error::Unreadable)?;
    Ok(input.application)
}

async fn add_entries(
    conn: &mut PgConnection,
    device: DeviceId,
    entries: &[Value],
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let host = devices::host_in(conn, device)
        .await
        .map_err(|error| Error::Watched(Box::new(error)))?;
    for entry in entries {
        let (Some(service), Some(published)) =
            (entry["service"].as_str(), entry["published"].as_u64())
        else {
            return Err(Error::Unreadable);
        };
        let input = WebInterfaceInput {
            label: Some(service.to_owned()),
            url: url(entry["address"].as_str().unwrap_or(&host), published),
            open_in: OpenIn::SystemBrowser,
        };
        web_interfaces::add_published(conn, device, &input, now)
            .await
            .map_err(|error| Error::Watched(Box::new(error)))?;
    }
    Ok(())
}

/// The Compose project that the applications program names for an application.
pub(in crate::work::jobs) fn project(application: uuid::Uuid) -> String {
    format!("anima-{}", application.simple())
}

/// Compose names the first container of a service `<project>-<service>-1`.
pub(in crate::work::jobs) fn container(project: &str, service: &str) -> String {
    format!("{project}-{service}-1")
}

/// An IPv6 address goes in brackets.
pub(in crate::work::jobs) fn url(host: &str, port: u64) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("http://[{host}]:{port}/")
    } else {
        format!("http://{host}:{port}/")
    }
}

#[cfg(test)]
mod tests {
    use daemon_core::wire::{ApplicationApply, CatalogueOverrideApply, WorkType};
    use uuid::Uuid;

    use super::application;

    #[test]
    fn h75_watch_reads_the_exact_application_from_each_versioned_apply() {
        let application_id = Uuid::from_u128(42);
        let hash = "a".repeat(64);
        let legacy = ApplicationApply {
            application: application_id,
            file_sha256: hash.clone(),
            environment_sha256: None,
            pull: true,
            keep: 1,
        };
        let override_apply = CatalogueOverrideApply {
            version: 1,
            request_id: Uuid::from_u128(7),
            request_revision: 1,
            plan_digest: hash.clone(),
            application: application_id,
            admission_id: Uuid::parse_str("00000000-0000-4000-8000-000000000003").unwrap(),
            file_sha256: hash,
            environment_sha256: None,
            pull: true,
            keep: 1,
        };
        let ordinary = serde_json::to_value(legacy).unwrap();
        let exact = serde_json::to_value(override_apply).unwrap();
        assert_eq!(
            application(WorkType::ApplicationApply, &ordinary).unwrap(),
            application_id
        );
        assert_eq!(
            application(WorkType::CatalogueOverrideApply, &exact).unwrap(),
            application_id
        );
        assert!(application(WorkType::CatalogueOverrideApply, &ordinary).is_err());
    }
}
