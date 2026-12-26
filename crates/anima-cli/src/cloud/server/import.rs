use serde_json::json;
use zeroize::Zeroizing;

use crate::cloud::account::{self, found};
use crate::cloud::documents::{
    CloudServerImport, CloudServers, cloud_server_import, cloud_servers,
};
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::one_time_secret::{Secret, ToFile, Works, show_once};
use crate::output::Table;
use cloud_server_import::ImportCloudServerInput;

#[derive(Debug, clap::Args)]
pub struct ImportArgs {
    /// The name or ID that the server has at the provider (`anima cloud account servers`). For a
    /// server in `anima cloud server list` that did not join, this gives a new code.
    server: String,
    /// The label or ID of the account. Leave it out when you have one account.
    #[arg(long)]
    account: Option<String>,
    /// The name of the new device: 1 to 63 small letters, digits and hyphens.
    #[arg(long)]
    name: Option<String>,
    #[command(flatten)]
    to_file: ToFile,
}

impl ImportArgs {
    /// Imports the server. When it is not a device yet, shows the line to run on it, and its
    /// install code once (CMD-014).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        self.to_file.check()?;
        let hub = invocation.hub()?;
        let account = account::find(&hub, self.account.as_deref()).await?;
        let input = ImportCloudServerInput {
            server: provider_id(&hub, &account.id, &self.server).await?,
            account: account.id,
            name: self.name,
        };
        let variables = cloud_server_import::Variables { input };
        let answer = hub.run::<CloudServerImport>(variables).await?;
        let (server, install) = (
            answer.import_cloud_server.server,
            answer.import_cloud_server.install,
        );
        let Some(install) = install else {
            return invocation.output.data(&server, |server| {
                let mut table = Table::record();
                table.pair("Imported", server.name.as_str());
                if let Some(device) = &server.device {
                    table.pair("Device", device.name.as_str());
                }
                table
            });
        };
        let code = Zeroizing::new(install.code);
        invocation.output.note(&format!(
            "Run this on {} as root or as a user with sudo. It asks for the install code, which expires {}.\n\n{}\n",
            server.name, install.expires_at, install.line
        ));
        let public = json!({
            "id": server.id, "name": server.name, "line": install.line,
            "expiresAt": install.expires_at,
        });
        let secret = Secret {
            label: "install code",
            field: "code",
            value: &code,
            to_file: &self.to_file,
            works: Works::Once,
        };
        show_once(invocation, &secret, public)
    }
}

/// The ID at the provider of a server that is not in Anima, or that takes a new install code.
async fn provider_id(hub: &Hub, account: &str, wanted: &str) -> Result<String, Failure> {
    let found = found::read(hub, account.to_owned()).await?;
    let mut ids: Vec<String> = (found.into_iter())
        .filter(|one| one.id == wanted || one.name == wanted)
        .map(|one| one.id)
        .collect();
    if ids.is_empty() {
        let known = hub.run::<CloudServers>(cloud_servers::Variables).await?;
        let waits = known.cloud_servers.into_iter().filter(|one| {
            let named = [&one.id, &one.name, &one.provider_name].contains(&&wanted.to_owned())
                || one.provider_id.as_deref() == Some(wanted);
            named && one.takes_install && one.account.id == account
        });
        ids.extend(waits.filter_map(|one| one.provider_id));
    }
    let hint = Some(Hint::run("anima cloud account servers"));
    match (ids.pop(), ids.is_empty()) {
        (Some(id), true) => Ok(id),
        (None, _) => Err(Failure::NotFound {
            message: format!(
                "The account has no server {wanted} that Anima can import or install again."
            ),
            hint,
        }),
        _ => Err(Failure::Usage {
            message: "More than one server has this name. Give the ID of one.".to_owned(),
            hint,
        }),
    }
}
