//! `anima gateway`: the providers of cloud models that the person connected (XP-15, MGW-016).

mod connect;
mod documents;
mod setup;

use serde_json::Value;

use self::documents::{
    GatewayCatalogue, GatewayDisconnect, GatewayOffer, GatewayUpstreams, gateway_catalogue,
    gateway_disconnect, gateway_offer, gateway_upstreams,
};
use crate::{
    failure::Failure,
    hub::{Hub, HubError},
    invocation::Invocation,
    output::{Phrase, Table, text::enum_name},
};

use gateway_upstreams::ModelUpstreamParts as Upstream;

#[derive(Debug, clap::Subcommand)]
pub enum GatewayCommand {
    /// List the connected model providers.
    List,
    /// Connect a model provider with your key.
    Connect(connect::ConnectArgs),
    /// List the models that a provider has now, at most 200.
    Models {
        /// The name of the connected provider.
        name: String,
        /// Only names that contain this text.
        #[arg(default_value = "")]
        search: String,
    },
    /// Choose the models that programs see. Replaces the choice before.
    Offer {
        /// The name of the connected provider.
        name: String,
        /// The names of the models at the provider. None offers no model.
        models: Vec<String>,
    },
    /// Show the settings of a coding program for your models.
    Setup(setup::SetupArgs),
    /// Forget a provider and its key.
    Disconnect {
        /// The name of the connected provider.
        name: String,
    },
}

/// The connected providers, by name.
///
/// # Errors
/// The hub's refusal.
pub(crate) async fn upstreams(hub: &Hub) -> Result<Vec<Upstream>, HubError> {
    Ok(hub
        .run::<GatewayUpstreams>(gateway_upstreams::Variables)
        .await?
        .model_upstreams)
}

fn names(heading: &'static str, names: &[String]) -> Table {
    let mut table = Table::new(vec![heading]);
    for name in names {
        table.row(vec![name.as_str().into()]);
    }
    table
}

fn listed(upstreams: &Vec<Upstream>) -> Table {
    let mut table = Table::new(vec!["NAME", "KIND", "PLACE", "MODELS"]);
    for upstream in upstreams {
        table.row(vec![
            upstream.name.as_str().into(),
            enum_name(&upstream.kind).into(),
            upstream.place.as_str().into(),
            upstream.models.len().to_string().into(),
        ]);
    }
    table
}

impl GatewayCommand {
    /// # Errors
    /// The hub's refusal; a missing token or answer.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List => {
                let upstreams = upstreams(&invocation.hub()?).await?;
                invocation.output.data(&upstreams, listed)
            }
            Self::Connect(args) => args.run(invocation).await,
            Self::Models { name, search } => {
                let asked = gateway_catalogue::Variables { name, search };
                let found = (invocation.hub()?.run::<GatewayCatalogue>(asked).await?)
                    .model_upstream_catalogue;
                invocation
                    .output
                    .data(&found, |found| names("MODEL", found))
            }
            Self::Offer { name, models } => {
                let asked = gateway_offer::Variables { name, models };
                let offered = (invocation.hub()?.run::<GatewayOffer>(asked).await?)
                    .set_model_upstream_models
                    .models;
                (invocation.output).data(&offered, |offered| names("OFFERED", offered))
            }
            Self::Setup(args) => args.run(invocation).await,
            Self::Disconnect { name } => disconnect(invocation, name).await,
        }
    }
}

async fn disconnect(invocation: &Invocation, name: String) -> Result<(), Failure> {
    invocation.before_question("The key works until you delete it at the provider.");
    invocation
        .prompter
        .confirm(Phrase::from("Disconnect ").strong(&name).plain("?"))?;
    let asked = gateway_disconnect::Variables { name };
    let gone: Value = (invocation.hub()?.run::<GatewayDisconnect>(asked).await?)
        .disconnect_model_upstream
        .into();
    invocation.output.data(&gone, |gone| {
        let mut table = Table::record();
        table.pair("Disconnected", gone.as_str().unwrap_or_default());
        table
    })
}
