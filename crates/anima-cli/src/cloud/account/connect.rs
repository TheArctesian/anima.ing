use std::collections::BTreeMap;
use std::path::PathBuf;

use zeroize::Zeroizing;

use cloud_connect::{CloudCredentialInput, ConnectCloudAccountInput};
use cloud_providers::{
    CloudProvidersCloudProviders as Provider, CloudProvidersCloudProvidersFields as Field,
};

use crate::cloud::documents::{CloudConnect, CloudProviders, cloud_connect, cloud_providers};
use crate::failure::Failure;
use crate::input;
use crate::invocation::Invocation;
use crate::output::Table;

const MAX_CREDENTIALS: usize = 64 * 1024;

#[derive(Debug, clap::Args)]
pub struct ConnectArgs {
    /// hetzner, digitalocean, vultr, aws, azure, google, ovhcloud or proxmox.
    provider: String,
    /// A name of your own; the hub takes one from the provider when you leave it out.
    #[arg(long, default_value = "")]
    label: String,
    /// The ID or exact label of an account that gets new credentials.
    #[arg(long)]
    replaces: Option<String>,
    /// A JSON object with the values of the form, from a file or - for standard input. Without it
    /// the command asks for each value, and for a file it asks for the path. A credential is never an argument.
    #[arg(long, value_name = "PATH")]
    credentials: Option<PathBuf>,
}

impl ConnectArgs {
    /// Asks for the form of the provider, and lets the hub check it.
    ///
    /// # Errors
    /// [`Failure::Usage`] for a provider or value that does not fit; the refusal of the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let providers = hub
            .run::<CloudProviders>(cloud_providers::Variables)
            .await?
            .cloud_providers;
        let keys: Vec<&str> = providers.iter().map(|one| &*one.key).collect();
        let provider = (providers.iter())
            .find(|one| one.key == self.provider)
            .ok_or_else(|| Failure::Usage {
                message: format!("The providers are {}.", keys.join(", ")),
                hint: None,
            })?;
        let replaces = match &self.replaces {
            Some(wanted) => Some(super::find(&hub, Some(wanted)).await?.id),
            None => None,
        };
        let credentials = match &self.credentials {
            Some(path) => from_file(invocation, path)?,
            None => asked(invocation, provider)?,
        };
        let account = hub
            .run::<CloudConnect>(cloud_connect::Variables {
                input: ConnectCloudAccountInput {
                    provider: self.provider,
                    label: self.label,
                    credentials,
                    replaces,
                },
            })
            .await?
            .connect_cloud_account;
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
) -> Result<Vec<CloudCredentialInput>, Failure> {
    let bytes = input::read(
        invocation.prompter,
        path,
        "the credentials",
        MAX_CREDENTIALS,
    )?;
    let values: BTreeMap<String, String> = serde_json::from_slice(&bytes)
        // The reason of serde can quote a value, so it is not shown.
        .map_err(|_| Failure::Usage {
            message:
                "The credentials must be a JSON object of texts, for example {\"token\": \"…\"}."
                    .to_owned(),
            hint: None,
        })?;
    Ok(values
        .into_iter()
        .map(|(key, value)| CloudCredentialInput { key, value })
        .collect())
}

fn asked(
    invocation: &Invocation,
    provider: &Provider,
) -> Result<Vec<CloudCredentialInput>, Failure> {
    let mut given = Vec::with_capacity(provider.fields.len());
    for field in &provider.fields {
        let value = answer(invocation, field)?;
        if !value.is_empty() {
            given.push(CloudCredentialInput {
                key: field.key.clone(),
                value: value.to_string(),
            });
        }
    }
    Ok(given)
}

fn answer(invocation: &Invocation, field: &Field) -> Result<Zeroizing<String>, Failure> {
    let link = field.link.as_deref().unwrap_or_default();
    invocation.before_question(format!("{} {link}", field.help).trim_end());
    let choices: Vec<&str> = field.choices.iter().map(|one| &*one.value).collect();
    let mut question = field.label.clone();
    if !choices.is_empty() {
        question = format!("{question} ({})", choices.join(", "));
    }
    if !field.required {
        question.push_str(" (optional)");
    }
    if field.file {
        let path =
            (invocation.prompter).ask(&format!("{question}, path of the file"), "--credentials")?;
        return text_of(invocation, std::path::Path::new(path.trim()), &field.label);
    }
    if field.secret {
        invocation.prompter.ask_secret(&question, "--credentials")
    } else {
        (invocation.prompter.ask(&question, "--credentials")).map(Zeroizing::new)
    }
}

fn text_of(
    invocation: &Invocation,
    path: &std::path::Path,
    what: &str,
) -> Result<Zeroizing<String>, Failure> {
    let bytes = input::read(invocation.prompter, path, what, MAX_CREDENTIALS)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| Failure::Input {
        what: what.to_owned(),
        reason: "it is not a text file".to_owned(),
    })?;
    Ok(Zeroizing::new(text.to_owned()))
}
