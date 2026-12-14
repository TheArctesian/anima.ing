//! Observed removal impact using the existing read schema (H88, K10 Section 6.4.8).

use serde::Serialize;
use uuid::Uuid;

use super::documents::{
    RemovalPlanMembers, RemovalPlanRoutes, removal_plan_members, removal_plan_routes,
};
use crate::{
    failure::Failure,
    hub::Hub,
    output::{Output, Table},
};

mod names;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Exact managed application ID from application list.
    application: Uuid,
    /// Exact device ID on which the managed application was observed.
    #[arg(long)]
    device: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Impact {
    application_id: String,
    device_id: String,
    containers: Vec<Member>,
    route_references: Vec<Route>,
    route_read: RouteRead,
    #[serde(flatten)]
    retention: Retention,
    removes_application_files: bool,
    volume_ownership: Evidence,
    bind_folders: Evidence,
    image_ownership: Evidence,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Retention {
    retain_data_by_default: bool,
    retain_images_by_default: bool,
    purge_requires_local_permission: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    id: String,
    name: Option<String>,
    observed_image: Option<String>,
}

#[derive(Serialize)]
struct Route {
    id: String,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum RouteRead {
    Observed,
    ScopeMismatch,
    Unavailable,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Evidence {
    Unknown,
}

pub(crate) async fn read(
    hub: &Hub,
    (application, device): (Uuid, Uuid),
) -> Result<Impact, Failure> {
    if application.is_nil() || device.is_nil() {
        return Err(Failure::Usage {
            message: "Use an exact managed application and device ID.".to_owned(),
            hint: None,
        });
    }
    let (application, device) = (application.to_string(), device.to_string());
    let observed = hub
        .run::<RemovalPlanMembers>(removal_plan_members::Variables {
            device_id: device.clone(),
        })
        .await?
        .containers;
    let mut containers: Vec<_> = observed
        .into_iter()
        .filter(|row| {
            row.managed_application_id.as_deref() == Some(application.as_str())
                && names::id(&row.id)
        })
        .map(|row| Member {
            id: row.id,
            name: names::container(&row.name).then_some(row.name),
            observed_image: names::image(&row.image).then_some(row.image),
        })
        .collect();
    if containers.is_empty() {
        return Err(Failure::NotFound {
            message: "No members of that managed application were observed on this device."
                .to_owned(),
            hint: None,
        });
    }
    containers.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    let (route_references, route_read) = routes(hub, (&application, &device)).await;
    Ok(Impact {
        application_id: application,
        device_id: device,
        containers,
        route_references,
        route_read,
        retention: Retention {
            retain_data_by_default: true,
            retain_images_by_default: true,
            purge_requires_local_permission: true,
        },
        removes_application_files: true,
        volume_ownership: Evidence::Unknown,
        bind_folders: Evidence::Unknown,
        image_ownership: Evidence::Unknown,
    })
}

async fn routes(hub: &Hub, (application, device): (&str, &str)) -> (Vec<Route>, RouteRead) {
    let reply = hub
        .run::<RemovalPlanRoutes>(removal_plan_routes::Variables {
            application_id: application.to_owned(),
        })
        .await;
    let Ok(reply) = reply else {
        return (Vec::new(), RouteRead::Unavailable);
    };
    let (exact, other): (Vec<_>, Vec<_>) = reply
        .application_routes
        .into_iter()
        .partition(|route| route.application_id == application && route.device_id == device);
    let references = exact
        .into_iter()
        .map(|route| Route {
            id: route.id,
            name: route.name,
        })
        .collect();
    (
        references,
        if other.is_empty() {
            RouteRead::Observed
        } else {
            RouteRead::ScopeMismatch
        },
    )
}

impl Args {
    pub(super) async fn run(self, hub: &Hub, output: Output) -> Result<(), Failure> {
        let plan = read(hub, (self.application, self.device)).await?;
        output.data(&plan, record)
    }
}

fn record(plan: &Impact) -> Table {
    let mut table = Table::record();
    table.pair("Application ID", plan.application_id.as_str());
    table.pair("Device ID", plan.device_id.as_str());
    for member in &plan.containers {
        table.pair(
            "Observed container",
            match &member.name {
                Some(name) => format!("{name} ({})", member.id),
                None => member.id.clone(),
            },
        );
        table.pair(
            "Observed image",
            member.observed_image.as_deref().unwrap_or("Unknown"),
        );
    }
    for route in &plan.route_references {
        table.pair("Route reference", format!("{} ({})", route.name, route.id));
    }
    match plan.route_read {
        RouteRead::Observed if plan.route_references.is_empty() => {
            table.pair("Route references", "None returned");
        }
        RouteRead::ScopeMismatch => table.pair(
            "Route references",
            "Incomplete · the Hub returned a different target",
        ),
        RouteRead::Unavailable => table.pair("Route references", "Unknown · read unavailable"),
        RouteRead::Observed => {}
    }
    table.pair(
        "Default",
        "Keep volumes, bind data, retained copies and images",
    );
    table.pair("App files", "Removed with containers and project networks");
    table.pair("Volumes, bind folders and image ownership", "Unknown");
    table.pair(
        "Purge permission",
        "The device must allow the Hub to delete volumes",
    );
    table
}
