use crate::cloud::documents::{CloudServers, cloud_servers};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::{Table, text::enum_name};

pub async fn run(invocation: &Invocation) -> Result<(), Failure> {
    let servers = (invocation.hub()?)
        .run::<CloudServers>(cloud_servers::Variables)
        .await?
        .cloud_servers;
    invocation.output.data(&servers, |servers| {
        let mut table = Table::new(vec![
            "ID", "NAME", "ACCOUNT", "TYPE", "LOCATION", "STATE", "FAULT",
        ]);
        for one in servers {
            table.row(vec![
                one.id.as_str().into(),
                one.name.as_str().into(),
                one.account.label.as_str().into(),
                one.type_.as_str().into(),
                one.location.as_str().into(),
                enum_name(&one.state).into(),
                one.fault.as_deref().unwrap_or_default().into(),
            ]);
        }
        table
    })
}
