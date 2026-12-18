//! Short-lived evidence of a physical network. Never print the identifier.
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkObservation {
    pub at: DateTime<Utc>,
    pub token: Option<[u8; 32]>,
}

impl std::fmt::Debug for NetworkObservation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NetworkObservation([redacted])")
    }
}

impl NetworkObservation {
    #[must_use]
    pub fn valid(&self, now: DateTime<Utc>) -> bool {
        now - self.at < TimeDelta::minutes(2)
            && self.at - now <= TimeDelta::seconds(30)
            && self.token != Some([0; 32])
    }
}

// Invalid optional location extensions cannot invalidate ordinary monitoring.
pub(super) fn optional<'de, D, T>(input: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = Box::<serde_json::value::RawValue>::deserialize(input)?;
    Ok(serde_json::from_str(value.get()).ok())
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NetworkScope(pub [u8; 32]);

impl std::fmt::Debug for NetworkScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NetworkScope([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn device_map_malformed_extensions_do_not_reject_metrics() {
        let body = json!({
            "device": uuid::Uuid::nil(), "series": [], "points": [],
            "location": {"fix": "not a coordinate"},
            "locationNetwork": {"at": "yesterday", "token": [1,2]}
        });
        let batch: crate::wire::Batch =
            serde_json::from_slice(&serde_json::to_vec(&body).unwrap()).unwrap();
        assert!(batch.location.is_none() && batch.location_network.is_none());
    }

    #[test]
    fn device_map_only_an_explicit_null_withdraws() {
        let mut body = json!({
            "device": uuid::Uuid::nil(), "series": [], "points": [],
            "location": {"at": Utc::now()}
        });
        let parse = |body: &serde_json::Value| {
            serde_json::from_str::<crate::wire::Batch>(&body.to_string()).unwrap()
        };
        assert!(parse(&body).location.is_none());
        body["location"]["fix"] = serde_json::Value::Null;
        assert!(parse(&body).location.unwrap().fix.is_none());
    }

    #[test]
    fn device_map_network_observation_is_short_lived_and_redacted() {
        let at = Utc::now();
        let value = NetworkObservation {
            at,
            token: Some([123; 32]),
        };
        assert!(value.valid(at));
        assert!(!value.valid(at + TimeDelta::minutes(2)));
        assert!(!value.valid(at - TimeDelta::seconds(31)));
        assert!(!format!("{value:?} {:?}", NetworkScope([123; 32])).contains("123"));
    }
}
