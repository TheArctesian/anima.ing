//! `anima gateway connect`. The key is never an argument (MGW-016).

use std::path::PathBuf;

use zeroize::Zeroize as _;

use super::documents::{GatewayConnect, gateway_connect};
use crate::{
    devices::credentials::input::{password, send_wiping},
    failure::Failure,
    invocation::Invocation,
    output::{Phrase, Table},
};

use gateway_connect::ModelUpstreamKind as Kind;

#[derive(Debug, clap::Args)]
pub struct ConnectArgs {
    /// A name of your own. Its models are then NAME/MODEL.
    name: String,
    #[command(flatten)]
    place: Place,
    /// A private file with the key, or - for standard input. Without it the command asks.
    #[arg(long, value_name = "PATH")]
    from_file: Option<PathBuf>,
}

#[derive(Debug, clap::Args)]
#[group(required = true, multiple = false)]
struct Place {
    /// The base address of a provider with the API of `OpenAI`, such as <https://api.example.com/v1>.
    #[arg(long)]
    url: Option<String>,
    /// Anthropic.
    #[arg(long)]
    anthropic: bool,
    /// Amazon Bedrock in your account, in this region.
    #[arg(long, value_name = "REGION")]
    bedrock: Option<String>,
    /// Microsoft Foundry in your account: the name of the resource.
    #[arg(long, value_name = "RESOURCE")]
    foundry: Option<String>,
}

impl Place {
    /// The kind, and the place as the hub takes it. Clap gives exactly one.
    fn split(self) -> (Kind, String) {
        if let Some(url) = self.url {
            (Kind::OPENAI_COMPATIBLE, url)
        } else if let Some(region) = self.bedrock {
            (Kind::BEDROCK, region)
        } else if let Some(resource) = self.foundry {
            (Kind::FOUNDRY, resource)
        } else {
            (Kind::ANTHROPIC, String::new())
        }
    }
}

impl ConnectArgs {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let (kind, place) = self.place.split();
        // MGW-022: the person agrees before the key leaves this computer.
        (invocation.prompter).confirm(
            Phrase::from("Send prompts for ")
                .strong(&self.name)
                .plain(" models through your hub to this provider?"),
        )?;
        let key = password(invocation.prompter, "Key", self.from_file.as_deref())?;
        let asked = gateway_connect::Variables {
            input: gateway_connect::ConnectModelUpstreamInput {
                name: self.name,
                kind,
                place,
                key: key.as_str().to_owned(),
                agreed: true,
            },
        };
        let answer = send_wiping::<GatewayConnect>(&hub, asked, |asked| asked.input.key.zeroize());
        let made = answer.await?.connect_model_upstream;
        invocation.output.data(&made, |made| {
            let mut table = Table::record();
            table.pair("Connected", made.name.as_str());
            let next = format!("anima gateway models {}", made.name);
            table.pair("Next", next.as_str());
            table
        })
    }
}
