//! The exact private route handoff and its scoped receipt.

use crate::{
    failure::Failure,
    hub::{Hub, HubError},
    invocation::Invocation,
    output::{Table, text::enum_name},
};

use super::documents::{
    HostingRouteRequestStatus, PrepareHostingRouteRequest, hosting_route_request_status,
    prepare_hosting_route_request,
};

pub type Prepared =
    prepare_hosting_route_request::PrepareHostingRouteRequestPrepareHostingRouteRequest;
pub type Status = hosting_route_request_status::HostingRouteRequestStatusHostingRouteRequest;

#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    /// The request ID returned by `route add --prepare`.
    id: String,
}

/// Submits an exact private proposal to the Hub for review.
///
/// # Errors
/// A Hub refusal or a failed request.
pub async fn prepare(
    hub: &Hub,
    (name, application_id, device_id, published_port): (String, String, String, i64),
) -> Result<Prepared, HubError> {
    let input = prepare_hosting_route_request::HostingRouteProposalInput {
        name,
        application_id,
        device_id,
        published_port,
        access: Some(prepare_hosting_route_request::ApplicationRouteAccess::PRIVATE),
    };
    Ok(hub
        .run::<PrepareHostingRouteRequest>(prepare_hosting_route_request::Variables { input })
        .await?
        .prepare_hosting_route_request)
}

/// Reads an exact request made by the current credential.
///
/// # Errors
/// A Hub refusal or a failed request.
pub async fn status(hub: &Hub, id: String) -> Result<Option<Status>, HubError> {
    Ok(hub
        .run::<HostingRouteRequestStatus>(hosting_route_request_status::Variables { id })
        .await?
        .hosting_route_request)
}

impl StatusArgs {
    /// Prints the scoped receipt.
    ///
    /// # Errors
    /// A missing request, a Hub refusal or a failed request.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let receipt =
            status(&invocation.hub()?, self.id)
                .await?
                .ok_or_else(|| Failure::NotFound {
                    message: "No private route request has that ID for this credential.".to_owned(),
                    hint: None,
                })?;
        invocation.output.data(&receipt, |row| {
            show(
                (&row.name, &row.device_name, row.published_port),
                (&row.id, &enum_name(&row.state), &row.review_path),
                (
                    row.route_id.as_deref(),
                    row.waits_for.as_ref().map(enum_name).as_deref(),
                    row.blocker.as_ref().map(enum_name).as_deref(),
                ),
            )
        })
    }
}

pub(super) fn show(
    (name, machine, port): (&str, &str, i64),
    (id, state, review): (&str, &str, &str),
    (route, waits, blocker): (Option<&str>, Option<&str>, Option<&str>),
) -> Table {
    let target = format!("{name} on {machine}:{port}");
    let mut table = Table::new(vec!["FIELD", "VALUE"]);
    table.row(vec!["Target".into(), target.into()]);
    table.row(vec!["Request".into(), id.into()]);
    table.row(vec!["State".into(), state.into()]);
    table.row(vec!["Review".into(), review.into()]);
    for (label, value) in [
        ("Approval", blocker),
        ("Route", route),
        ("Waits for", waits),
    ] {
        if let Some(value) = value {
            table.row(vec![label.into(), value.into()]);
        }
    }
    table
}
