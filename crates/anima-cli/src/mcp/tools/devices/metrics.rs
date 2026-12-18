use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::read::gone;
use crate::devices::documents::{DeviceMetrics, device_metrics};
use crate::devices::get::resolve;
use crate::devices::metrics::{Range, Series, gap_count, unit};
use crate::hub::Hub;
use crate::mcp::arguments::{object, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MetricsInput {
    /// The device's id or exact name.
    device: String,
    /// HOUR (default), DAY or WEEK.
    #[serde(default)]
    range: Range,
    /// Add up to 60 points to each series.
    #[serde(default)]
    detail: bool,
}

const POINTS_SHOWN: usize = 60;

pub fn definition() -> Definition {
    Definition::new::<MetricsInput>(
        "anima_device_metrics",
        Access::Read,
        Effect::Reads,
        "A device's metrics (CPU, memory, disk, network, GPU, load) over the last \
         HOUR, DAY or WEEK. Returns each series with its last, lowest and highest \
         value; detail adds up to 60 points per series. Empty when the device sends \
         no metrics.",
    )
    .returns(&[
        (
            "storage",
            "object",
            "Current device-configured folder sizes and Docker mount, when available.",
        ),
        ("device", "object", "The device: id and name."),
        ("range", "string", "The selected HOUR, DAY or WEEK."),
        (
            "resolutionSeconds",
            "integer",
            "Width of one Hub aggregation bucket.",
        ),
        (
            "series",
            "array",
            "Each unit, timestamps, gap and detail truncation.",
        ),
    ])
}

pub async fn metrics(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: MetricsInput = parse(arguments)?;
    let id = resolve(hub, &input.device).await?;
    let variables = device_metrics::Variables {
        id: id.clone(),
        range: input.range.k1(),
    };
    let device = hub
        .run::<DeviceMetrics>(variables)
        .await?
        .device
        .ok_or_else(|| ToolError::Refused(gone(&id)))?;
    let series: Vec<Value> = device
        .metrics
        .iter()
        .map(|series| summary(series, input.range, input.detail))
        .collect();
    Ok(Value::Object(object([
        ("device", json!({ "id": device.id, "name": device.name })),
        ("series", Value::Array(series)),
        ("storage", json!(device.storage)),
        ("range", json!(input.range)),
        ("resolutionSeconds", json!(input.range.resolution_seconds())),
    ])))
}

/// Keep the entire source range when computing summaries and gaps.
fn summary(series: &Series, range: Range, detail: bool) -> Value {
    let points = &series.points;
    let values = points.iter().map(|point| point.value);
    let last = points.last();
    let mut item = json!({
        "kind": series.kind, "label": series.label, "gpuIndex": series.gpu_index,
        "unit": unit(&series.kind),
        "last": last.map(|point| point.value), "lastAt": last.map(|point| &point.at),
        "lowest": values.clone().reduce(f64::min), "highest": values.reduce(f64::max),
        "pointCount": points.len(), "gapCount": gap_count(series, range),
        "truncated": detail && points.len() > POINTS_SHOWN,
    });
    if detail {
        let count = points.len().min(POINTS_SHOWN);
        let shown: Vec<_> = (0..count)
            .map(|index| &points[index * (points.len() - 1) / (count.saturating_sub(1).max(1))])
            .collect();
        item["points"] = json!(shown);
    }
    item
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_009_a_series_is_short_unless_detail_asks_for_points() {
        let points: Vec<Value> = (0_i32..168)
            .map(|index| {
                let at = chrono::DateTime::UNIX_EPOCH + chrono::TimeDelta::hours(i64::from(index));
                json!({ "at": at, "value": f64::from(index), "min": null, "max": null })
            })
            .collect();
        let series: Series = serde_json::from_value(json!({
            "kind": "CPU_PERCENT", "label": "", "gpuIndex": null, "points": points,
        }))
        .unwrap();
        let brief = summary(&series, Range::Week, false);
        assert_eq!(
            (
                brief["last"].clone(),
                brief["lowest"].clone(),
                brief["highest"].clone(),
            ),
            (json!(167.0), json!(0.0), json!(167.0))
        );
        assert!(brief.get("points").is_none());
        let detailed = summary(&series, Range::Week, true);
        assert_eq!(detailed["truncated"], true);
        assert_eq!(detailed["unit"], "%");
        assert_eq!(detailed["gapCount"], 0);
        let shown = detailed["points"].as_array().unwrap();
        assert_eq!(shown.len(), POINTS_SHOWN);
        assert_eq!(shown.first(), points.first());
        assert_eq!(shown.last(), points.last());
        assert_eq!(detailed["lastAt"], points[167]["at"]);
    }
}
