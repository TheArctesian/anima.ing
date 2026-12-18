use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::documents::{DeviceMetrics, device_metrics};
use super::get::resolve;
use super::watch;
use crate::failure::{Failure, Hint};
use crate::invocation::Invocation;
use crate::output::text::enum_name;
use crate::output::{Cell, Table};

#[derive(Debug, clap::Args)]
pub struct MetricsArgs {
    /// The device's ID or its exact name.
    device: String,
    /// How far back.
    #[arg(long, value_enum, default_value_t = Range::Hour)]
    range: Range,
    /// Print each new reading until interrupted, instead of the series.
    #[arg(long, conflicts_with = "range")]
    watch: bool,
}

#[derive(Clone, Copy, Debug, Default, clap::ValueEnum, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum Range {
    #[default]
    Hour,
    Day,
    Week,
}

impl MetricsArgs {
    /// Prints one row for each series, or with `--json` every point.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if self.watch {
            return watch::metrics::run(&self.device, invocation).await;
        }
        let hub = invocation.hub()?;
        let id = resolve(&hub, &self.device).await?;
        let variables = device_metrics::Variables {
            id: id.clone(),
            range: self.range.k1(),
        };
        let device = hub
            .run::<DeviceMetrics>(variables)
            .await?
            .device
            .ok_or_else(|| Failure::NotFound {
                message: format!("No device has the ID {id}."),
                hint: Some(Hint::run("anima device list")),
            })?;
        invocation
            .output
            .data(&Report::new(&device, self.range), table)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Report<'a> {
    id: &'a str,
    name: &'a str,
    range: Range,
    resolution_seconds: u16,
    storage: &'a device_metrics::DeviceMetricsDeviceStorage,
    metrics: Vec<ObservedSeries<'a>>,
}

pub(crate) type Series = device_metrics::DeviceMetricsDeviceMetrics;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ObservedSeries<'a> {
    #[serde(flatten)]
    data: &'a Series,
    unit: Option<&'static str>,
    gap_count: usize,
    truncated: bool,
}

impl<'a> Report<'a> {
    fn new(device: &'a device_metrics::DeviceMetricsDevice, range: Range) -> Self {
        Self {
            id: &device.id,
            name: &device.name,
            storage: &device.storage,
            range,
            resolution_seconds: range.resolution_seconds(),
            metrics: device
                .metrics
                .iter()
                .map(|data| ObservedSeries {
                    data,
                    unit: unit(&data.kind),
                    gap_count: gap_count(data, range),
                    truncated: false,
                })
                .collect(),
        }
    }
}

/// The intervals between observed points that the graphical chart breaks.
pub(crate) fn gap_count(series: &Series, range: Range) -> usize {
    let threshold = chrono::TimeDelta::milliseconds(i64::from(range.resolution_seconds()) * 2_500);
    series
        .points
        .windows(2)
        .filter(|pair| {
            chrono::DateTime::parse_from_rfc3339(&pair[0].at)
                .and_then(|first| {
                    chrono::DateTime::parse_from_rfc3339(&pair[1].at).map(|last| last - first)
                })
                .is_ok_and(|elapsed| elapsed > threshold)
        })
        .count()
}

pub(crate) fn unit(kind: &device_metrics::MetricKind) -> Option<&'static str> {
    match kind {
        device_metrics::MetricKind::CPU_PERCENT
        | device_metrics::MetricKind::MEMORY_PERCENT
        | device_metrics::MetricKind::DISK_PERCENT
        | device_metrics::MetricKind::GPU_PERCENT
        | device_metrics::MetricKind::VRAM_PERCENT
        | device_metrics::MetricKind::DISK_BUSY_PERCENT
        | device_metrics::MetricKind::BATTERY_PERCENT => Some("%"),
        device_metrics::MetricKind::MEMORY_BYTES
        | device_metrics::MetricKind::DISK_BYTES
        | device_metrics::MetricKind::VRAM_BYTES
        | device_metrics::MetricKind::GPU_MEMORY_BYTES => Some("B"),
        device_metrics::MetricKind::NETWORK_IN_BPS
        | device_metrics::MetricKind::NETWORK_OUT_BPS
        | device_metrics::MetricKind::DISK_READ_BPS
        | device_metrics::MetricKind::DISK_WRITE_BPS => Some("B/s"),
        device_metrics::MetricKind::UPTIME_SECONDS => Some("s"),
        device_metrics::MetricKind::GPU_TEMPERATURE_C => Some("°C"),
        device_metrics::MetricKind::GPU_POWER_W => Some("W"),
        device_metrics::MetricKind::LOAD_1
        | device_metrics::MetricKind::LOAD_5
        | device_metrics::MetricKind::LOAD_15 => Some("load"),
        device_metrics::MetricKind::Other(_) => None,
    }
}

fn table(report: &Report<'_>) -> Table {
    let mut table = Table::new(vec![
        "KIND", "LABEL", "UNIT", "BUCKET", "POINTS", "LATEST", "MIN", "MAX",
    ]);
    for item in &report.metrics {
        let series = item.data;
        let values = series.points.iter().map(|point| point.value);
        let latest = series.points.last().map(|point| point.value);
        table.row(vec![
            enum_name(&series.kind).into(),
            series.label.as_str().into(),
            item.unit.unwrap_or("-").into(),
            format!("{} s", report.resolution_seconds).into(),
            series.points.len().to_string().into(),
            number(latest),
            number(values.clone().reduce(f64::min)),
            number(values.reduce(f64::max)),
        ]);
    }
    table
}

fn number(value: Option<f64>) -> Cell {
    value.map_or_else(|| "-".into(), |value| format!("{value:.2}").into())
}

impl Range {
    pub(crate) const fn k1(self) -> device_metrics::MetricRange {
        match self {
            Self::Hour => device_metrics::MetricRange::HOUR,
            Self::Day => device_metrics::MetricRange::DAY,
            Self::Week => device_metrics::MetricRange::WEEK,
        }
    }

    /// MET-003 fixes the Hub aggregation bucket for each range.
    pub(crate) const fn resolution_seconds(self) -> u16 {
        match self {
            Self::Hour => 60,
            Self::Day => 600,
            Self::Week => 3_600,
        }
    }
}
