use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

macro_rules! documents {
    ($($name:ident),+ $(,)?) => { $(
        #[derive(GraphQLQuery)]
        #[graphql(
            schema_path = "schema.graphql",
            query_path = "src/devices/lease/operations.graphql",
            response_derives = "Serialize"
        )]
        pub(crate) struct $name;
    )+ };
}

documents!(
    AndroidEmulatorOffers,
    DeviceLeaseList,
    DeviceLeaseRequest,
    DeviceLeaseRenew,
    DeviceLeaseRelease,
    DeviceLeaseConfirmPhone,
    DeviceLeasePhoneReceipt,
    DeviceLeaseWatch,
);
