use async_graphql::{EmptyMutation, EmptySubscription, Object, Schema, Value};

use super::{Limits, MAX_RESPONSE_BYTES};

struct OversizeQuery;

#[Object]
impl OversizeQuery {
    async fn device_threshold_alerts(&self) -> String {
        "x".repeat(MAX_RESPONSE_BYTES)
    }

    async fn ordinary(&self) -> String {
        "x".repeat(MAX_RESPONSE_BYTES)
    }
}

#[tokio::test]
async fn threshold_operation_size_caps_the_actual_encoded_response() {
    let schema = Schema::build(OversizeQuery, EmptyMutation, EmptySubscription)
        .extension(Limits)
        .finish();
    let refused = schema.execute("{ deviceThresholdAlerts }").await;
    assert_eq!(refused.data, Value::Null);
    assert_eq!(refused.errors.len(), 1);
    assert!(refused.errors[0].message.contains("response limit"));
    let ordinary = schema.execute("{ ordinary }").await;
    assert_eq!(ordinary.errors, [] as [async_graphql::ServerError; 0]);
    assert!(serde_json::to_vec(&ordinary).unwrap().len() > MAX_RESPONSE_BYTES);
}
