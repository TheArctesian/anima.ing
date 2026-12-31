use serde::Serialize;

use super::{
    change::content,
    documents::{DnsChanges, DnsRecords, dns_changes, dns_records},
    table, text,
};
use crate::{failure::Failure, hub::Hub, invocation::Invocation, output::Table};

#[derive(Debug, clap::Args)]
pub struct ListArgs {
    /// The ID or exact label of one connected account. All of them without it.
    #[arg(long)]
    account: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct RecordsArgs {
    /// The name of the domain, for example example.com.
    domain: String,
    /// The ID or exact label of the account that has it.
    #[arg(long)]
    account: Option<String>,
}

/// A domain with the account that has it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Listed {
    account: String,
    account_label: String,
    #[serde(flatten)]
    domain: super::Domain,
}

/// Why the domains of an account are not in the list.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Unread {
    account: String,
    account_label: String,
    fault: String,
}

/// The domains of each account that fits, and the accounts that did not answer.
pub(crate) async fn list(
    hub: &Hub,
    account: Option<&str>,
) -> Result<(Vec<Listed>, Vec<Unread>), Failure> {
    let (mut listed, mut unread) = (Vec::new(), Vec::new());
    for account in super::fitting(hub, account).await? {
        match super::domains(hub, &account).await {
            Ok(domains) => listed.extend(domains.into_iter().map(|domain| Listed {
                account: account.id.clone(),
                account_label: account.label.clone(),
                domain,
            })),
            Err(Failure::Hub(error)) => unread.push(Unread {
                account: account.id,
                account_label: account.label,
                fault: error.to_string(),
            }),
            Err(other) => return Err(other),
        }
    }
    Ok((listed, unread))
}

pub(crate) async fn records(
    hub: &Hub,
    account: Option<&str>,
    domain: &str,
) -> Result<Vec<dns_records::DnsRecordsDnsRecords>, Failure> {
    let (account, domain) = super::domain(hub, account, domain).await?;
    let variables = dns_records::Variables {
        account: account.id,
        domain: domain.id,
    };
    Ok(hub.run::<DnsRecords>(variables).await?.dns_records)
}

/// The changes that wait for the approval of a person.
pub(crate) async fn waiting(hub: &Hub) -> Result<Vec<dns_changes::DnsChangeParts>, Failure> {
    let variables = dns_changes::Variables {};
    Ok(hub.run::<DnsChanges>(variables).await?.dns_changes)
}

pub(super) async fn run_waiting(invocation: &Invocation, hub: &Hub) -> Result<(), Failure> {
    invocation.output.data(&waiting(hub).await?, |changes| {
        let mut table = Table::new(vec!["DOMAIN", "NOW", "AFTER", "ASKED BY", "ID"]);
        for change in changes {
            let change = serde_json::to_value(change).unwrap_or_default();
            let person = change["byPerson"] == true;
            table.row(vec![
                text(change.get("domainName")).into(),
                content(&change, "before").into(),
                content(&change, "after").into(),
                if person { "a person" } else { "a program" }.into(),
                text(change.get("id")).into(),
            ]);
        }
        table
    })
}

impl ListArgs {
    pub(in crate::domains) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let (listed, unread) = list(&invocation.hub()?, self.account.as_deref()).await?;
        for one in &unread {
            let said = format!(
                "{} did not list its domains: {}",
                one.account_label, one.fault
            );
            invocation.output.message(&*said);
        }
        let answer = serde_json::json!({ "domains": listed, "unread": unread });
        invocation.output.data(&answer, |_| {
            let columns = [
                ("DOMAIN", "/name"),
                ("STATE", "/state"),
                ("ACCOUNT", "/accountLabel"),
                ("ID", "/id"),
            ];
            table(&columns, &listed)
        })
    }
}

impl RecordsArgs {
    pub(in crate::domains) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let records = records(&hub, self.account.as_deref(), &self.domain).await?;
        invocation.output.data(&records, |records| {
            let columns = [
                ("TYPE", "/content/kind"),
                ("NAME", "/content/name"),
                ("VALUE", "/content/value"),
                ("MADE BY ANIMA", "/madeByAnima"),
                ("ID", "/id"),
            ];
            table(&columns, records)
        })
    }
}
