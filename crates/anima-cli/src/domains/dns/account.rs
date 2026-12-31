use std::path::PathBuf;

use zeroize::Zeroizing;

use super::{
    documents::{
        DnsConnect, DnsDisconnect, DnsProviders, dns_connect, dns_disconnect, dns_providers,
    },
    table,
};
use crate::{
    failure::Failure,
    input,
    invocation::Invocation,
    output::{Phrase, Table},
};

const MAX_TOKEN: usize = 4096;

#[derive(Debug, clap::Subcommand)]
pub enum AccountCommand {
    /// List the connected DNS accounts.
    List,
    /// Connect a DNS account with a token. Its domains are then in Anima.
    Connect(ConnectArgs),
    /// Forget an account and its token. Its records stay at the provider.
    Disconnect(DisconnectArgs),
}

#[derive(Debug, clap::Args)]
pub struct ConnectArgs {
    /// The provider. Cloudflare is the only one now.
    #[arg(default_value = "cloudflare")]
    provider: String,
    /// A name of your own; the hub takes one from the provider when you leave it out.
    #[arg(long, default_value = "")]
    label: String,
    /// The ID or exact label of an account that gets a new token.
    #[arg(long)]
    replaces: Option<String>,
    /// A file with the token, or - for standard input. Without it the command asks. A token is
    /// never an argument.
    #[arg(long, value_name = "PATH")]
    token_file: Option<PathBuf>,
}

#[derive(Debug, clap::Args)]
pub struct DisconnectArgs {
    /// The ID or exact label of the account.
    account: String,
}

impl AccountCommand {
    pub(in crate::domains) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List => {
                let accounts = super::accounts(&invocation.hub()?).await?;
                invocation.output.data(&accounts, |accounts| {
                    let columns = [
                        ("LABEL", "/label"),
                        ("PROVIDER", "/provider/name"),
                        ("FAULT", "/fault"),
                        ("ID", "/id"),
                    ];
                    table(&columns, accounts)
                })
            }
            Self::Connect(args) => args.run(invocation).await,
            Self::Disconnect(args) => args.run(invocation).await,
        }
    }
}

/// The one account with this ID or exact label.
async fn one(invocation: &Invocation, wanted: &str) -> Result<(String, String), Failure> {
    let mut fitting = super::fitting(&invocation.hub()?, Some(wanted)).await?;
    match (fitting.pop(), fitting.is_empty()) {
        (Some(account), true) => Ok((account.id, account.label)),
        _ => Err(Failure::Usage {
            message: "More than one DNS account fits. Give the ID of one.".to_owned(),
            hint: None,
        }),
    }
}

impl ConnectArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let providers = hub
            .run::<DnsProviders>(dns_providers::Variables)
            .await?
            .dns_providers;
        let keys: Vec<&str> = providers.iter().map(|one| &*one.key).collect();
        let provider = (providers.iter())
            .find(|one| one.key == self.provider)
            .ok_or_else(|| Failure::Usage {
                message: format!("The providers are {}.", keys.join(", ")),
                hint: None,
            })?;
        let replaces = match &self.replaces {
            Some(wanted) => Some(one(invocation, wanted).await?.0),
            None => None,
        };
        let token = if let Some(path) = &self.token_file {
            from_file(invocation, path)?
        } else {
            invocation.before_question(&format!(
                "Make a token on this page of {}, then paste it here: {}",
                provider.name, provider.token_link
            ));
            (invocation.prompter).ask_secret("Token", "--token-file")?
        };
        let account = hub
            .run::<DnsConnect>(dns_connect::Variables {
                input: dns_connect::ConnectDnsAccountInput {
                    provider: self.provider,
                    label: self.label,
                    token: token.trim().to_owned(),
                    replaces,
                },
            })
            .await?
            .connect_dns_account;
        invocation.output.data(&account, |account| {
            let mut table = Table::record();
            table.pair("Connected", account.label.as_str());
            table.pair("Provider", account.provider.name.as_str());
            table.pair("ID", account.id.as_str());
            table
        })
    }
}

fn from_file(
    invocation: &Invocation,
    path: &std::path::Path,
) -> Result<Zeroizing<String>, Failure> {
    let bytes = input::read(invocation.prompter, path, "the token", MAX_TOKEN)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| Failure::Input {
        what: "the token".to_owned(),
        reason: "it is not text".to_owned(),
    })?;
    Ok(Zeroizing::new(text.to_owned()))
}

impl DisconnectArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let (id, label) = one(invocation, &self.account).await?;
        invocation.before_question(
            "The hub forgets the token. The records stay at the provider. The token works until you delete it there.",
        );
        invocation
            .prompter
            .confirm(Phrase::from("Disconnect ").strong(&label).plain("?"))?;
        let id = invocation
            .hub()?
            .run::<DnsDisconnect>(dns_disconnect::Variables { id })
            .await?
            .disconnect_dns_account;
        invocation.output.data(&id, |_| {
            let mut table = Table::record();
            table.pair("Disconnected", label.as_str());
            table
        })
    }
}
