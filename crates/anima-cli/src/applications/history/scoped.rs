//! The agent and CLI share the same scoped K1 read, including a nullable grant result.

use serde::Serialize;
use uuid::Uuid;

use crate::{
    failure::Failure,
    hub::Hub,
    output::{
        Cell, Output, Table,
        text::{enum_name, shell_word},
    },
};

use super::super::documents::{ApplicationHistorySummary, application_history_summary as k1};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Summary {
    application_id: Uuid,
    device_id: Uuid,
    history: Option<k1::ApplicationHistorySummaryApplicationHistorySummary>,
}

pub(crate) async fn read(
    hub: &Hub,
    (application_id, device_id): (Uuid, Uuid),
    (limit, after): (u16, Option<String>),
) -> Result<Summary, Failure> {
    if !(1..=50).contains(&limit) {
        return Err(Failure::Usage {
            message: "Choose between 1 and 50 items for scoped history.".to_owned(),
            hint: None,
        });
    }
    let history = hub
        .read_history::<ApplicationHistorySummary>(k1::Variables {
            application_id: application_id.to_string(),
            device_id: device_id.to_string(),
            first: i64::from(limit),
            after,
        })
        .await?
        .application_history_summary;
    Ok(Summary {
        application_id,
        device_id,
        history,
    })
}

pub(super) fn print(output: Output, result: &Summary) -> Result<(), Failure> {
    output.data(result, table)?;
    if let Some(page) = &result.history
        && page.page_info.has_next_page
        && let Some(after) = &page.page_info.end_cursor
    {
        output.note(&format!(
            "Continue with the same application and machine and --after {}.",
            shell_word(after)
        ));
    }
    Ok(())
}

fn table(result: &Summary) -> Table {
    let Some(page) = &result.history else {
        let mut table = Table::record();
        table.pair(
            "History",
            "Unavailable for this application and machine.".to_owned(),
        );
        return table;
    };
    let mut table = Table::new(vec![
        "ENTRY",
        "KIND",
        "STATE",
        "REASON",
        "QUEUED AT",
        "ENDED AT",
    ]);
    for row in &page.nodes {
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
