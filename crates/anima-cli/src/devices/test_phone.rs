//! The operator's enrollment and removal of selected test phones.

use graphql_client::GraphQLQuery;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{failure::Failure, invocation::Invocation, output::Table};

macro_rules! documents {
    ($($name:ident),+ $(,)?) => { $(
        #[derive(GraphQLQuery)]
        #[graphql(
            schema_path = "schema.graphql",
            query_path = "src/devices/test_phone/operations.graphql",
            response_derives = "Serialize"
        )]
        struct $name;
    )+ };
}

documents!(TestPhoneList, TestPhoneEnroll, TestPhoneRemove);

const ENROLL_NOTICE: &str = "A lease may install apps and create files on this test phone. Returning it removes the apps and files added by that lease.";

#[derive(Debug, clap::Subcommand)]
pub enum TestPhoneCommand {
    /// List phones already enrolled on this account.
    List,
    /// Enroll one current selection from the enrolled node.
    #[command(long_about = ENROLL_NOTICE)]
    Enroll(EnrollArgs),
    /// Remove enrollment and end leases of this phone.
    Remove(RemoveArgs),
}

#[derive(Debug, clap::Args)]
pub struct EnrollArgs {
    #[arg(long)]
    node: Uuid,
    /// The expiring selection printed on the enrolled node.
    #[arg(long)]
    selection: Uuid,
    /// Reuse this ID to check the exact same confirmation.
    #[arg(long)]
    request_id: Uuid,
}

#[derive(Debug, clap::Args)]
pub struct RemoveArgs {
    /// The stable ID shown by test-phone list.
    id: Uuid,
}

impl TestPhoneCommand {
    /// Use the exact current hub and its saved operator authorization.
    ///
    /// # Errors
    /// Returns a cancellation, a hub refusal, or a local output error.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        match self {
            Self::List => {
                let result = hub.run::<TestPhoneList>(test_phone_list::Variables).await?;
                show(invocation, result.enrolled_test_phones)
            }
            Self::Enroll(offer) => {
                invocation
                    .prompter
                    .confirm(&format!("{ENROLL_NOTICE} Enroll this selected test phone?"))?;
                let result = hub
                    .run::<TestPhoneEnroll>(test_phone_enroll::Variables {
                        input: test_phone_enroll::EnrollTestPhoneInput {
                            node_id: offer.node.to_string(),
                            selection: offer.selection.to_string(),
                            request_id: offer.request_id.to_string(),
                        },
                    })
                    .await?;
                show(invocation, result.enroll_test_phone)
            }
            Self::Remove(phone) => {
                invocation
                    .prompter
                    .confirm("Remove this test phone and end any active lease?")?;
                let result = hub
                    .run::<TestPhoneRemove>(test_phone_remove::Variables {
                        id: phone.id.to_string(),
                    })
                    .await?;
                invocation.output.data(&result.remove_test_phone, |id| {
                    let mut table = Table::record();
                    table.pair("Removed", id.as_str());
                    table
                })
            }
        }
    }
}

fn show(invocation: &Invocation, phones: impl Serialize) -> Result<(), Failure> {
    let value = serde_json::to_value(phones).map_err(|error| Failure::Write {
        reason: error.to_string(),
    })?;
    invocation.output.data(&value, |value| {
        let mut table = Table::new(vec!["PHONE", "PLATFORM", "ENROLLED NODE"]);
        let rows = value
            .as_array()
            .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
        for row in rows {
            let field = |name: &str| row.get(name).and_then(Value::as_str).unwrap_or("—");
            table.row(vec![
                field("id").into(),
                field("platform").into(),
                field("nodeId").into(),
            ]);
        }
        table
    })
}
