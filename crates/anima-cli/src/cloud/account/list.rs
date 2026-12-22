use crate::cloud::documents::{CloudAccounts, cloud_accounts};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::{Table, text::enum_name};

pub async fn run(invocation: &Invocation) -> Result<(), Failure> {
    let accounts = (invocation.hub()?)
        .run::<CloudAccounts>(cloud_accounts::Variables)
        .await?
        .cloud_accounts;
    invocation.output.data(&accounts, |accounts| {
        let mut table = Table::new(vec!["ID", "LABEL", "PROVIDER", "STATE", "FAULT"]);
        for one in accounts {
            table.row(vec![
                one.id.as_str().into(),
                one.label.as_str().into(),
                one.provider.name.as_str().into(),
                enum_name(&one.state).into(),
                one.fault.as_deref().unwrap_or_default().into(),
            ]);
        }
        table
    })
}
