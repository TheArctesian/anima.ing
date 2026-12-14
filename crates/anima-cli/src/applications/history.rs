//! H82: operator reads of one managed application's work through existing K1 authority.

use serde::Serialize;
use uuid::Uuid;

pub(crate) mod scoped;

use super::documents::{ApplicationHistory, application_history};
use crate::{
    failure::Failure,
    hub::Hub,
    output::{
        Cell, Output, Table,
        text::{enum_name, shell_word},
    },
};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Managed application UUID from application list/show or a job receipt.
    application: Uuid,
    /// Read scoped history on this exact machine with an opted-in agent key.
    #[arg(long)]
    device: Option<Uuid>,
    /// Work items per page, newest first. Includes rollbacks on supported Hubs.
    #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u16).range(1..=100))]
    limit: u16,
    /// Continue with the end cursor of the previous page for this application.
    #[arg(long)]
    after: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct History {
    application_id: String,
    #[serde(flatten)]
    page: application_history::ApplicationHistoryApplicationWork,
}

impl Args {
    pub(super) async fn run(self, hub: &Hub, output: &Output) -> Result<(), Failure> {
        if let Some(device) = self.device {
            let result =
                scoped::read(hub, (self.application, device), (self.limit, self.after)).await?;
            return scoped::print(*output, &result);
        }
        let application_id = self.application.to_string();
        let variables = application_history::Variables {
            application_id: application_id.clone(),
            first: i64::from(self.limit),
            after: self.after,
        };
        let page = hub
            .read_history::<ApplicationHistory>(variables)
            .await?
            .application_work;
        let found = History {
            application_id,
            page,
        };
        output.data(&found, table)?;
        if found.page.page_info.has_next_page
            && let Some(after) = &found.page.page_info.end_cursor
        {
            output.note(&format!(
                "Continue with the same application and --after {}.",
                shell_word(after)
            ));
        }
        Ok(())
    }
}

fn table(found: &History) -> Table {
    let mut table = Table::new(vec![
        "JOB",
        "KIND",
        "STATE",
        "REASON",
        "QUEUED AT",
        "ENDED AT",
    ]);
    for row in &found.page.nodes {
        table.row(vec![
            Cell::new(&row.id),
            enum_name(&row.kind).into(),
            enum_name(&row.state).into(),
            Cell::new(row.reason.as_deref().unwrap_or("-")),
            Cell::new(&row.queued_at),
            Cell::new(row.ended_at.as_deref().unwrap_or("-")),
        ]);
    }
    table
}
