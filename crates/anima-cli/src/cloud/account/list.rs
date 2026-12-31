use super::Account;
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
        let mut table = Table::new(vec![
            "ID", "LABEL", "PROVIDER", "SERVERS", "A MONTH", "STATE", "FAULT",
        ]);
        for one in accounts {
            table.row(vec![
                one.id.as_str().into(),
                one.label.as_str().into(),
                one.provider.name.as_str().into(),
                (one.most_servers)
                    .map_or_else(|| "no limit".to_owned(), |most| format!("at most {most}"))
                    .into(),
                month(one).into(),
                enum_name(&one.state).into(),
                one.fault.as_deref().unwrap_or_default().into(),
            ]);
        }
        table
    })
}

/// What a month costs now, its limit, and how many servers are not in it.
fn month(account: &Account) -> String {
    let Account {
        monthly_cost,
        monthly_limit,
        currency,
        unpriced_servers,
        ..
    } = account;
    let limit = monthly_limit.map(|limit| format!(" of {limit:.2}"));
    let cost = format!("{monthly_cost:.2}{} {currency}", limit.unwrap_or_default());
    match unpriced_servers {
        0 => cost.trim_end().to_owned(),
        unpriced => format!("{}, {unpriced} with no price", cost.trim_end()),
    }
}
