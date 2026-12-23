use super::Account;
use crate::cloud::documents::{CloudAccountLimit, cloud_account_limit};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;
use cloud_account_limit::CloudAccountLimitsInput;

#[derive(Debug, clap::Args)]
#[command(group(clap::ArgGroup::new("change").required(true).multiple(true)))]
pub struct LimitArgs {
    /// The ID or exact label of the account.
    account: String,
    /// The most that a month of all its servers may cost, before tax, in the currency of the account.
    #[arg(long, value_name = "AMOUNT", group = "change")]
    monthly: Option<f64>,
    /// Remove the monthly limit.
    #[arg(long, group = "change", conflicts_with = "monthly")]
    no_monthly: bool,
    /// The most servers at the same time.
    #[arg(long, value_name = "NUMBER", group = "change")]
    servers: Option<i64>,
    /// Remove the limit on the number of servers.
    #[arg(long, group = "change", conflicts_with = "servers")]
    no_servers: bool,
}

impl LimitArgs {
    /// Changes the given limits; the other one stays.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let account = super::find(&hub, Some(&self.account)).await?;
        let input = self.limits(&account);
        let variables = cloud_account_limit::Variables {
            id: account.id,
            input,
        };
        let limited = hub
            .run::<CloudAccountLimit>(variables)
            .await?
            .set_cloud_account_limits;
        invocation.output.data(&limited, |limited| {
            let mut table = Table::record();
            table.pair("Account", limited.label.as_str());
            let monthly = limited.monthly_limit.map_or_else(
                || "no limit".to_owned(),
                |limit| {
                    format!(
                        "{:.2} of {limit:.2} {} used",
                        limited.monthly_cost, limited.currency
                    )
                },
            );
            table.pair("A month", monthly.as_str());
            if limited.unpriced_servers > 0 {
                let unpriced = limited.unpriced_servers.to_string();
                table.pair("Servers with no price", unpriced.as_str());
            }
            let servers = (limited.most_servers)
                .map_or_else(|| "no limit".to_owned(), |most| format!("at most {most}"));
            table.pair("Servers", servers.as_str());
            table
        })
    }

    fn limits(&self, now: &Account) -> CloudAccountLimitsInput {
        CloudAccountLimitsInput {
            monthly: (self.monthly.or(now.monthly_limit)).filter(|_| !self.no_monthly),
            servers: (self.servers.or(now.most_servers)).filter(|_| !self.no_servers),
        }
    }
}
