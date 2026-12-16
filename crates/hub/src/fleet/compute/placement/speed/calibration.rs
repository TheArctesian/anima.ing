//! Device-local correction of the bandwidth estimate. No recorded prompt,
//! generated text or client identity belongs in the estimator.
use super::{GIB, ModelSpeed, Tiers, active, traffic};
use crate::ids::DeviceId;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use std::collections::HashMap;
use std::fmt::Write as _;
use uuid::Uuid;

mod cohort;
#[derive(Clone, Copy)]
pub(super) struct Target<'a> {
    pub size: u64,
    pub repo: &'a str,
    pub variant: Option<(&'a str, &'a str)>,
    pub backend: &'a str,
    pub context: Option<u64>,
}

#[derive(Default, sqlx::FromRow)]
pub(crate) struct Sample {
    device: Uuid,
    repository: String,
    size: i64,
    rate: f64,
    revision: String,
    quantisation: String,
    engine: Option<String>,
    backend: Option<String>,
    release: Option<String>,
    context: Option<i64>,
    local_layers: Option<i64>,
    age: i64,
    waited_ms: i64,
    first_byte_ms: Option<i64>,
}

#[derive(Clone, Copy)]
pub(crate) struct Evidence<'a> {
    pub(super) samples: &'a [Sample],
    pub(super) bandwidth: Option<daemon_core::wire::Bandwidth>,
}

#[derive(Default)]
pub(crate) struct History {
    rows: HashMap<DeviceId, Vec<Sample>>,
    bandwidth: HashMap<DeviceId, daemon_core::wire::Bandwidth>,
}

impl History {
    // Limit work before joining copy metadata. The partial index skips all
    // old or ineligible receipts. A removed copy stops contributing immediately.
    pub(crate) async fn read(
        db: &PgPool,
        ids: &[DeviceId],
        now: DateTime<Utc>,
    ) -> Result<Self, sqlx::Error> {
        let rows = sqlx::query_as::<_, Sample>(
            "SELECT c.device_id AS device, c.repository, c.size_bytes AS size, c.quantisation, c.revision,
                u.rate, u.dispatch->>'engine' AS engine, u.dispatch->>'backend' AS backend,
                u.dispatch->>'release' AS release, (u.dispatch->>'context')::bigint AS context,
                (u.dispatch->>'localLayers')::bigint AS local_layers, u.first_byte_ms,u.waited_ms,
                EXTRACT(EPOCH FROM ($3::timestamptz - u.started_at))::bigint AS age
             FROM unnest($1::uuid[]) AS d(id)
             LEFT JOIN compute.device_policies p ON p.device_id=d.id
             CROSS JOIN LATERAL (
                 SELECT copy_id,dispatch,first_byte_ms,waited_ms,started_at,id,1000::float8 * output_tokens / local_decode_ms AS rate
                 FROM compute.model_address_uses
                 WHERE computer_id=d.id AND node_id=d.id AND local_decode_ms IS NOT NULL
                   AND outcome='done' AND output_tokens BETWEEN 16 AND 131072
                   AND started_at BETWEEN greatest($2::timestamptz, p.changed_at) AND $3
                 ORDER BY started_at DESC,id DESC LIMIT 96
             ) u
             JOIN compute.copies c ON c.id=u.copy_id AND c.device_id=d.id ORDER BY u.started_at DESC,u.id DESC",
        )
        .bind(ids.iter().copied().map(Uuid::from).collect::<Vec<_>>())
        .bind(now - chrono::Duration::days(14))
        .bind(now)
        .fetch_all(db)
        .await?;
        let mut history = Self {
            bandwidth: crate::work::jobs::bandwidth(db, ids, now).await?,
            rows: HashMap::new(),
        };
        for row in rows {
            history
                .rows
                .entry(DeviceId::from(row.device))
                .or_default()
                .push(row);
        }
        Ok(history)
    }

    pub(crate) fn on(&self, device: DeviceId) -> Evidence<'_> {
        Evidence {
            samples: self.rows.get(&device).map_or(&[], Vec::as_slice),
            bandwidth: self.bandwidth.get(&device).copied(),
        }
    }
}

// Compare the same standard cache for both workloads. The caller still applies
// the correction to the estimate for the requested context.
fn tier(size: u64, tiers: Tiers) -> (bool, bool) {
    let need = size.saturating_add(2 * GIB);
    (
        need > tiers.gpu,
        need > tiers.gpu.saturating_add(tiers.host),
    )
}

pub(super) fn adjust(
    estimate: &mut ModelSpeed,
    target: Target<'_>,
    tiers: Tiers,
    samples: &[Sample],
) {
    let Target { size, repo, .. } = target;
    let group = cohort::Group::select(target, samples);
    let mut exact = Vec::new();
    let mut related = Vec::new();
    let sparse = active(repo) < 1.0;
    for sample in samples.iter().filter(|s| group.includes(s)) {
        let Ok(bytes) = u64::try_from(sample.size) else {
            continue;
        };
        let ratio = active(&sample.repository);
        if !(0.05..=2000.0).contains(&sample.rate)
            || bytes < size.div_ceil(2)
            || bytes > size.saturating_mul(2)
            || (ratio < 1.0) != sparse
            || tier(bytes, tiers) != tier(size, tiers)
        {
            continue;
        }
        if group.direct(sample) {
            exact.push(sample.rate);
        } else if sample.repository != repo
            && let Some(base) = traffic(bytes, ratio, tiers, 2 * GIB)
        {
            related.push(sample.rate / base.high.midpoint(base.low));
        }
    }
    if exact.len() >= 3 {
        let Some(base) = traffic(size, active(repo), tiers, 2 * GIB) else {
            return;
        };
        let prior = base.high.midpoint(base.low);
        let measured = median(&mut exact);
        // A model can consistently outperform a generic bandwidth assumption.
        // Bound the influence of that assumption once we have direct evidence.
        let blended = 0.8 * measured + 0.2 * prior.clamp(measured / 2.0, measured * 2.0);
        calibrate(estimate, blended / prior, exact.len(), "this model");
        let _ = write!(estimate.basis, " (median {measured:.2} tokens/s)");
        group.describe(estimate, samples);
    } else if related.len() >= 5 {
        let correction = median(&mut related).clamp(0.25, 4.0);
        calibrate(
            estimate,
            0.6 + 0.4 * correction,
            related.len(),
            "similar models",
        );
    }
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let count = values.len();
    values[(count - 1) / 2].midpoint(values[count / 2])
}

fn calibrate(estimate: &mut ModelSpeed, factor: f64, count: usize, source: &str) {
    estimate.low *= factor;
    estimate.high *= factor;
    let _ = write!(
        estimate.basis,
        " · calibrated from {count} local runs of {source}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn predict(rates: &[f64], repo: &str, size: u64) -> ModelSpeed {
        let tiers = Tiers {
            gpu: 10 * GIB,
            host: 8 * GIB,
            bandwidth: 300.0,
            label: "GPU",
            measured: None,
        };
        let samples: Vec<_> = rates
            .iter()
            .map(|&rate| Sample {
                device: Uuid::nil(),
                repository: "example/dense".to_owned(),
                size: 5 << 30,
                rate,
                ..Sample::default()
            })
            .collect();
        let mut result = traffic(size, active(repo), tiers, 2 * GIB).unwrap();
        adjust(
            &mut result,
            Target {
                size,
                repo,
                variant: None,
                backend: "cuda",
                context: None,
            },
            tiers,
            &samples,
        );
        result
    }

    #[test]
    fn same_model_uses_a_bounded_median_after_three_runs() {
        let rate = |runs: &[f64]| predict(runs, "example/dense", 5 * GIB).high;
        let base = rate(&[]);
        assert_eq!(rate(&[8.0, 8.0]).to_bits(), base.to_bits());
        assert_eq!(
            rate(&[8.0, 8.0, 8.0]).to_bits(),
            rate(&[8.0, 1999.0, 8.0]).to_bits()
        );
        assert!(rate(&[8.0; 3]) < base);
        for observed in [1.2, 91.30, 450.0] {
            let range = predict(&[observed; 3], "example/dense", 5 * GIB);
            assert!((range.low..=range.high).contains(&observed));
        }
        assert_eq!(
            rate(&[0.0, f64::NAN, f64::INFINITY]).to_bits(),
            base.to_bits()
        );
    }

    #[test]
    fn transfer_needs_five_comparable_samples_and_stays_in_its_tier() {
        let changed = |repo, size| {
            predict(&[20.0; 5], repo, size)
                .basis
                .contains("similar models")
        };
        assert!(changed("other", 6 * GIB));
        assert!(
            !predict(&[20.0; 4], "other", 6 * GIB)
                .basis
                .contains("calibrated")
        );
        assert!(!changed("other", 9 * GIB));
        assert!(!changed("other", GIB));
        assert!(!changed("other/35B-A3B", 6 * GIB));
    }
}
