//! H128. A pre-H128 Hub can reject the additive history argument during validation.
//! Retry only that read, using the same token, variables, root and result fields.
use graphql_client::GraphQLQuery;

use super::legacy_required;
use crate::{
    applications::documents::{
        ApplicationHistory, ApplicationHistorySummary, LegacyApplicationHistory,
        LegacyApplicationHistorySummary, application_history, application_history_summary,
        legacy_application_history, legacy_application_history_summary,
    },
    hub::{Hub, HubError, answer, encode},
};

impl Hub {
    pub(crate) async fn read_history(
        &self,
        variables: application_history::Variables,
    ) -> Result<application_history::ResponseData, HubError> {
        let body = <ApplicationHistory as GraphQLQuery>::build_query(variables);
        let (status, bytes) = self.post(encode(&body)).await?;
        if legacy_required(status, &bytes, true, |message| {
            message
                == r#"Unknown argument "includeBack" on field "applicationWork" of type "Query"."#
        }) {
            let legacy = <LegacyApplicationHistory as GraphQLQuery>::build_query(
                legacy_application_history::Variables {
                    application_id: body.variables.application_id,
                    first: body.variables.first,
                    after: body.variables.after,
                },
            );
            return self.send(&legacy).await;
        }
        answer::read(status, &bytes)
    }

    pub(crate) async fn read_history_summary(
        &self,
        variables: application_history_summary::Variables,
    ) -> Result<application_history_summary::ResponseData, HubError> {
        let body = <ApplicationHistorySummary as GraphQLQuery>::build_query(variables);
        let (status, bytes) = self.post(encode(&body)).await?;
        if legacy_required(status, &bytes, true, |message| {
            message
                == r#"Unknown argument "includeBack" on field "applicationHistorySummary" of type "Query"."#
        }) {
            let legacy = <LegacyApplicationHistorySummary as GraphQLQuery>::build_query(
                legacy_application_history_summary::Variables {
                    application_id: body.variables.application_id,
                    device_id: body.variables.device_id,
                    first: body.variables.first,
                    after: body.variables.after,
                },
            );
            return self.send(&legacy).await;
        }
        answer::read(status, &bytes)
    }
}
