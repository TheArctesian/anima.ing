use crate::cloud::documents::{CloudServerEnd, cloud_server_end};
use crate::failure::Failure;
use crate::hub::scalars::DateTime;
use crate::invocation::Invocation;
use crate::output::Table;
use cloud_server_end::CloudServerEndInput;

/// When the hub deletes a server by itself, whichever comes first.
#[derive(Clone, Copy, Debug, Default, clap::Args)]
pub struct End {
    /// Delete the server with its disk after this many hours, 1 to 8760.
    #[arg(long, value_name = "HOURS")]
    pub delete_after_hours: Option<i64>,
    /// Delete it after this many idle minutes, 30 to 4320: under 5 percent of the processor and
    /// no session, job or agent. A server that only waits for visitors is idle too.
    #[arg(long, value_name = "MINUTES")]
    pub idle_minutes: Option<i64>,
}

#[derive(Debug, clap::Args)]
pub struct EndArgs {
    /// The name or ID of the server.
    server: String,
    #[command(flatten)]
    end: End,
    /// Keep the server until you delete it.
    #[arg(
        long,
        conflicts_with_all = ["delete_after_hours", "idle_minutes"],
        required_unless_present_any = ["delete_after_hours", "idle_minutes"]
    )]
    keep: bool,
}

impl EndArgs {
    /// Replaces what was chosen before.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let server = super::find(&hub, &self.server).await?;
        let input = CloudServerEndInput {
            delete_after_hours: self.end.delete_after_hours,
            idle_minutes: self.end.idle_minutes,
        };
        let changed = hub
            .run::<CloudServerEnd>(cloud_server_end::Variables {
                id: server.id,
                input,
            })
            .await?
            .set_cloud_server_end;
        invocation.output.data(&changed, |changed| {
            let mut table = Table::record();
            table.pair("Server", changed.name.as_str());
            let end = words(changed.delete_at.as_ref(), changed.idle_minutes);
            let end = end.unwrap_or_else(|| "until you delete it".to_owned());
            table.pair("Stays", end.as_str());
            table
        })
    }
}

/// How long a server stays, or `None` when nothing ends it.
pub fn words(delete_at: Option<&DateTime>, idle_minutes: Option<i64>) -> Option<String> {
    let at = delete_at.map(|at| format!("until {at}"));
    let idle = idle_minutes.map(|minutes| format!("until {minutes} minutes idle"));
    match (at, idle) {
        (Some(at), Some(idle)) => Some(format!("{at} or {idle}")),
        (at, idle) => at.or(idle),
    }
}
