//! Clean up a machine: its stopped containers, unused networks and unused images (task H11;
//! HOST-023; K10 Section 6.4.10). Only a login queues it, and the command asks first (OD-HOST-69).
//! There is no volume choice: a volume goes only with its application.
pub mod plan;

use crate::{devices::get::resolve, failure::Failure, invocation::Invocation, output::Table};

use super::super::documents::{
    DockerPruneStatus, QueueDockerPrune, docker_prune_status, queue_docker_prune,
};

#[derive(Debug, clap::Args)]
pub struct Prune {
    /// An enrolled device's ID or exact name.
    device: String,
    /// Remove the stopped containers of the applications that Anima installed.
    #[arg(long)]
    containers: bool,
    /// Remove the images pulled for an application that no container uses.
    #[arg(long)]
    images: bool,
    /// Remove the networks of an application that no container uses.
    #[arg(long)]
    networks: bool,
}

#[derive(Debug, clap::Args)]
pub struct Status {
    /// Clean-up ID printed when the clean-up was queued.
    id: String,
}

impl Prune {
    /// The members to remove: those named, or all three when none is named.
    fn what(&self) -> Vec<queue_docker_prune::DockerPruneMember> {
        use queue_docker_prune::DockerPruneMember as Member;
        let all = !(self.containers || self.images || self.networks);
        [
            (self.containers, Member::CONTAINERS),
            (self.networks, Member::NETWORKS),
            (self.images, Member::IMAGES),
        ]
        .into_iter()
        .filter_map(|(named, member)| (all || named).then_some(member))
        .collect()
    }

    /// Ask to confirm (or take `--yes`, CMD-024), then queue the clean-up as the signed-in
    /// operator. Nothing is sent when the operator declines.
    ///
    /// # Errors
    /// An unknown device, [`Failure::Declined`], or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device_id = resolve(&hub, &self.device).await?;
        let what = self.what();
        let names: Vec<_> = what.iter().map(member_words).collect();
        invocation.prompter.confirm(&format!(
            "Remove the {} that no application on {} uses?",
            names.join(", "),
            self.device
        ))?;
        let input = queue_docker_prune::DockerPruneInput { device_id, what };
        let answer = hub
            .run::<QueueDockerPrune>(queue_docker_prune::Variables { input })
            .await?
            .queue_docker_prune;
        let value = serde_json::to_value(&answer).unwrap_or_default();
        invocation.output.data(&answer, |_| record(&value))
    }
}

impl Status {
    /// Read the latest state of this clean-up.
    ///
    /// # Errors
    /// Missing clean-up or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = invocation
            .hub()?
            .run::<DockerPruneStatus>(docker_prune_status::Variables { id: self.id })
            .await?
            .docker_prune
            .ok_or_else(|| Failure::NotFound {
                message: "No clean-up has that ID.".to_owned(),
                hint: None,
            })?;
        let value = serde_json::to_value(&answer).unwrap_or_default();
        invocation.output.data(&answer, |_| record(&value))
    }
}

fn member_words(member: &queue_docker_prune::DockerPruneMember) -> &'static str {
    use queue_docker_prune::DockerPruneMember as Member;
    match member {
        Member::CONTAINERS => "stopped containers",
        Member::NETWORKS => "networks",
        Member::IMAGES => "images",
        Member::Other(_) => "other",
    }
}

/// One table for the queue answer and the status answer, which have the same fields.
fn record(value: &serde_json::Value) -> Table {
    let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
    let mut table = Table::record();
    table.pair("Clean-up ID", text("id"));
    table.pair("Device ID", text("deviceId"));
    table.pair("State", text("state"));
    if let Some(reason) = value["reason"].as_str() {
        table.pair("Reason", reason);
    }
    let what: Vec<_> = value["what"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|member| member.as_str())
        .map(str::to_lowercase)
        .collect();
    table.pair("Removes", what.join(", "));
    for (key, label) in [
        ("containers", "Containers removed"),
        ("networks", "Networks removed"),
        ("images", "Images removed"),
    ] {
        if let Some(count) = value["removed"][key]["count"].as_u64() {
            table.pair(label, count.to_string());
        }
    }
    table
}
