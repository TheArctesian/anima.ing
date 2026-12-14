//! H128. A pre-H128 Hub can reject the additive history argument during validation.
//! Retry only that read, using the same token, variables, root and result fields.
use graphql_client::GraphQLQuery;

use super::legacy_required;
use crate::hub::{Hub, HubError, answer, encode};

impl Hub {
    pub(crate) async fn read_history<Q: GraphQLQuery>(
        &self,
        variables: Q::Variables,
    ) -> Result<Q::ResponseData, HubError> {
        let mut body = Q::build_query(variables);
        let (status, bytes) = self.post(encode(&body)).await?;
        let legacy = match body.operation_name {
            "ApplicationHistory"
                if legacy_required(status, &bytes, true, |message| {
                    message
                        == r#"Unknown argument "includeBack" on field "applicationWork" of type "Query"."#
                }) =>
            {
                Some((
                    "LegacyApplicationHistory",
                    include_str!("../../applications/history_legacy.graphql"),
                ))
            }
            "ApplicationHistorySummary"
                if legacy_required(status, &bytes, true, |message| {
                    message
                        == r#"Unknown argument "includeBack" on field "applicationHistorySummary" of type "Query"."#
                }) =>
            {
                Some((
                    "LegacyApplicationHistorySummary",
                    include_str!("../../applications/history_summary_legacy.graphql"),
                ))
            }
            _ => None,
        };
        if let Some((name, document)) = legacy {
            body.operation_name = name;
            body.query = document;
            return self.send(&body).await;
        }
        answer::read(status, &bytes)
    }
}
