//! The person's accounts at DNS providers (HOST-076): their domains, their records and exact
//! changes that a person approves. No MCP tool connects an account or approves a change (MCP-004,
//! MCP-005).

pub(crate) mod account;
pub(crate) mod change;
mod documents;
pub(crate) mod reading;
pub(crate) mod tools;

use serde::Serialize;
use serde_json::{Value, to_value};

use self::documents::{DnsAccounts, DnsDomains, dns_accounts, dns_domains};
use crate::{
    failure::{Failure, Hint},
    hub::Hub,
    output::Table,
};

use dns_accounts::DnsAccountParts as Account;
use dns_domains::DnsDomainsDnsDomains as Domain;

pub(crate) async fn accounts(hub: &Hub) -> Result<Vec<Account>, Failure> {
    Ok(hub
        .run::<DnsAccounts>(dns_accounts::Variables)
        .await?
        .dns_accounts)
}

pub(crate) async fn domains(hub: &Hub, account: &Account) -> Result<Vec<Domain>, Failure> {
    let account = account.id.clone();
    Ok(hub
        .run::<DnsDomains>(dns_domains::Variables { account })
        .await?
        .dns_domains)
}

/// The accounts with this ID or exact label; each one when nothing is wanted.
pub(crate) async fn fitting(hub: &Hub, wanted: Option<&str>) -> Result<Vec<Account>, Failure> {
    let mut accounts = accounts(hub).await?;
    accounts.retain(|one| wanted.is_none_or(|text| one.id == text || one.label == text));
    if accounts.is_empty() {
        return Err(Failure::NotFound {
            message: "No connected DNS account fits.".to_owned(),
            hint: Some(Hint::run("anima domain account list")),
        });
    }
    Ok(accounts)
}

/// The one domain with this name or ID in the accounts that fit.
pub(crate) async fn domain(
    hub: &Hub,
    account: Option<&str>,
    wanted: &str,
) -> Result<(Account, Domain), Failure> {
    let name = wanted.trim_end_matches('.').to_ascii_lowercase();
    let mut found = Vec::new();
    for account in fitting(hub, account).await? {
        for domain in domains(hub, &account).await? {
            if domain.name == name || domain.id == wanted {
                found.push((account.clone(), domain));
            }
        }
    }
    let hint = Some(Hint::run("anima domain list"));
    match (found.pop(), found.is_empty()) {
        (Some(one), true) => Ok(one),
        (None, _) => Err(Failure::NotFound {
            message: "No connected account has this domain.".to_owned(),
            hint,
        }),
        _ => Err(Failure::Usage {
            message: "More than one account has this domain. Name one with --account.".to_owned(),
            hint,
        }),
    }
}

/// A table of the text fields of the rows; a dash where a row has none.
fn table<T: Serialize>(columns: &[(&'static str, &str)], rows: &[T]) -> Table {
    let mut table = Table::new(columns.iter().map(|(title, _)| *title).collect());
    for row in rows {
        let row = to_value(row).unwrap_or_default();
        let cell = |(_, path): &(&str, &str)| text(row.pointer(path)).into();
        table.row(columns.iter().map(cell).collect());
    }
    table
}

fn text(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "—".to_owned(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Bool(yes)) => if *yes { "yes" } else { "no" }.to_owned(),
        Some(other) => other.to_string(),
    }
}
