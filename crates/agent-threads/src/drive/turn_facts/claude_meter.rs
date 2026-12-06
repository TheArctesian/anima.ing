//! Cumulative per-session counters from verified Claude Code result frames.

use serde_json::Value;
use uuid::Uuid;

use super::{ClaudeUsageScope, Usage};

const MAX_MODELS: usize = 32;
const MAX_SAFE_COUNT: u64 = (1 << 53) - 1;

pub(super) fn cumulative(value: &Value, scope: ClaudeUsageScope, turn: &Usage) -> Option<Usage> {
    let ClaudeUsageScope::Attested(attested) = scope else {
        return None;
    };
    let session = value["session_id"].as_str()?;
    if Uuid::parse_str(session).ok()? != attested || value["is_error"] != false {
        return None;
    }
    Uuid::parse_str(value["uuid"].as_str()?).ok()?;
    let models = value["modelUsage"].as_object()?;
    if models.is_empty() || models.len() > MAX_MODELS {
        return None;
    }
    let sum = |field: &str| {
        models.values().try_fold(0_u64, |total, model| {
            total.checked_add(model[field].as_u64()?)
        })
    };
    let cached_input = sum("cacheReadInputTokens")?;
    let cache_write_input = sum("cacheCreationInputTokens")?;
    let input = sum("inputTokens")?
        .checked_add(cached_input)?
        .checked_add(cache_write_input)?;
    let output = sum("outputTokens")?;
    if input < turn.input
        || output < turn.output
        || input > MAX_SAFE_COUNT
        || output > MAX_SAFE_COUNT
    {
        return None;
    }
    Some(Usage {
        input,
        output,
        cached_input: Some(cached_input),
        cache_write_input: Some(cache_write_input),
        cost_usd: turn.cost_usd.and_then(|total| list_price(models, total)),
        // The runner binds the provider session to the Anima-assigned ID before projection.
        provider_session: Some(session.to_owned()),
        ..*turn
    })
}

fn list_price(models: &serde_json::Map<String, Value>, total: f64) -> Option<f64> {
    let models_price = models.values().try_fold(0.0, |sum, model| {
        let estimate = model["costUSD"].as_f64()?;
        (model["costBasis"] == "list"
            && model["provider"] == "firstParty"
            && estimate.is_finite()
            && estimate >= 0.0)
            .then_some(sum + estimate)
    })?;
    // The provider aggregates decimal estimates with binary floating point.
    let rounding = f64::EPSILON * 32.0 * total.max(models_price);
    (total.is_finite()
        && total >= 0.0
        && models_price.is_finite()
        && (total - models_price).abs() <= rounding)
        .then_some(total)
}
