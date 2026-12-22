//! HOST-064 (task H315): whether each image of the file that the install takes has a build for
//! the processor of the machine, read apart from the recipe and the form, so that a hub from
//! before the task leaves only this row unknown.

use graphql_client::GraphQLQuery;

use super::Observation;
use crate::hub::Hub;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/catalogue/plan_platform.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
struct CataloguePlanPlatform;

pub(crate) use catalogue_plan_platform::CataloguePlanPlatformCatalogueEntryPlatformFit as PlatformFit;
use catalogue_plan_platform::CataloguePlatformFitCode as Code;

pub(super) async fn read(hub: &Hub, entry: &str, device: &str) -> Observation<PlatformFit> {
    let variables = catalogue_plan_platform::Variables {
        id: entry.to_owned(),
        device_id: device.to_owned(),
    };
    match hub.run::<CataloguePlanPlatform>(variables).await {
        Ok(data) => data.catalogue_entry.map_or_else(
            || Observation::failed("NOT_FOUND"),
            |found| Observation::observed(found.platform_fit),
        ),
        Err(error) => Observation::failed(error.code().as_str()),
    }
}

/// One line: the platform of the machine and, when it does not fit, the services with no build.
pub(super) fn summary(fit: &PlatformFit) -> String {
    let platform = fit.platform.as_deref().unwrap_or("unknown");
    match fit.code {
        Code::FITS => format!("Fits {platform}"),
        Code::NOT_FOR_THIS_PROCESSOR => format!(
            "Not for this processor · no {platform} build of {}",
            fit.services.join(", ")
        ),
        Code::UNKNOWN | Code::Other(_) => fit.reason.clone(),
    }
}
