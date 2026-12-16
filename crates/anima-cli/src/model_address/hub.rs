use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::hub::Hub;
use crate::model_library::held_key::Fetched;

use super::documents::{ModelAddressModels, model_address_models};
use super::policy::Refusal;

const KEY: &str = "query ModelAddressKey { modelAddressKey { version value previousEndsAt } }";
const LEGACY_ROUTE: &str = "mutation RouteModelRequest($model:String!, $node:String, $wait:Int!, $refresh:Boolean) { routeModelRequest(model:$model,node:$node,wait:$wait,refresh:$refresh) { copy node { id name } server load engine choice code retryAfter resolved { model tag copy } } }";

const ROUTE: &str = "mutation RouteModelRequest($model:String!, $node:String, $wait:Int!, $refresh:Boolean,$waiter:ID) { routeModelRequest(model:$model,node:$node,wait:$wait,refresh:$refresh,waiter:$waiter) { copy loadJob step node { id name } server load engine choice code retryAfter resolved { model tag copy } } }";

#[derive(Deserialize)]
pub(super) struct Node {
    pub id: Uuid,
    pub name: String,
}

#[derive(Deserialize)]
pub(super) struct Route {
    pub engine: String,
    pub copy: Uuid,
    pub node: Node,
    pub server: Uuid,
    pub choice: String,
    pub resolved: Option<Resolved>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Resolved {
    pub model: String,
    tag: String,
    copy: Uuid,
}

pub(super) async fn report(
    hub: &Hub,
    records: &[super::usage::Record],
    dropped: i32,
) -> Result<(), Refusal> {
    const DOCUMENT: &str = "mutation ReportModelUse($records:[ModelUseInput!]!, $dropped:Int) { reportModelUse(records:$records,dropped:$dropped) }";
    let call = ("ReportModelUse", DOCUMENT, "reportModelUse");
    let mut variables = json!({ "records": records, "dropped": dropped });
    // An older hub can reject the optional field before the mutation runs.
    // Only retry the idempotent receipt, retaining the same IDs.
    let answer = match query(hub, call, variables.clone()).await {
        Err(_) if without_timings(&mut variables) => query(hub, call, variables).await?,
        result => result?,
    };
    if answer != Value::Bool(true) {
        return Err(Refusal::HUB);
    }
    Ok(())
}

fn without_timings(variables: &mut Value) -> bool {
    let mut removed = false;
    if let Some(records) = variables["records"].as_array_mut() {
        for record in records.iter_mut().filter_map(Value::as_object_mut) {
            removed |= record.remove("dispatch").is_some();
            removed |= record.remove("placementVersion").is_some();
            removed |= record.remove("decodeMs").is_some();
        }
    }
    removed
}

async fn query(hub: &Hub, call: (&str, &str, &str), variables: Value) -> Result<Value, Refusal> {
    let (operation, query, field) = call;
    let request = json!({ "operationName": operation, "query": query, "variables": variables });
    let (mut data, error) = hub.send_raw(&request).await.map_err(|_| Refusal::HUB)?;
    if error.is_some() {
        return Err(Refusal::HUB);
    }
    let value = data
        .get_mut("data")
        .and_then(|data| data.get_mut(field))
        .ok_or(Refusal::HUB)?
        .take();
    if value.is_null() {
        return Err(Refusal::HUB);
    }
    Ok(value)
}

pub(super) async fn key(hub: &Hub) -> Result<Fetched, Refusal> {
    let mut wire = query(hub, ("ModelAddressKey", KEY, "modelAddressKey"), json!({})).await?;
    let Value::String(value) = wire["value"].take() else {
        return Err(Refusal::HUB);
    };
    let value = Zeroizing::new(value);
    let version = wire["version"]
        .as_i64()
        .and_then(|number| i32::try_from(number).ok())
        .ok_or(Refusal::HUB)?;
    let previous_ends_at =
        serde_json::from_value(wire["previousEndsAt"].take()).map_err(|_| Refusal::HUB)?;
    Ok(Fetched {
        version,
        value,
        previous_ends_at,
    })
}

pub(super) async fn models(hub: &Hub) -> Result<Vec<Value>, Refusal> {
    let catalog = hub
        .run::<ModelAddressModels>(model_address_models::Variables)
        .await
        .map_err(|_| Refusal::HUB)?;
    catalog
        .model_address_models
        .into_iter()
        .map(|model| {
            let mut entry = serde_json::to_value(model).map_err(|_| Refusal::HUB)?;
            let fields = entry.as_object_mut().ok_or(Refusal::HUB)?;
            fields.insert("object".to_owned(), json!("model"));
            fields.insert("owned_by".to_owned(), json!("anima"));
            Ok(entry)
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Loading {
    pub step: Option<String>,
    pub copy: Option<Uuid>,
    pub node: Option<Node>,
    pub load_job: Option<Uuid>,
}

pub(super) enum Poll {
    Loading(Loading),
    Ready(Route),
}

pub(super) async fn stop(hub: &Hub, copy: Uuid, job: Uuid, waiter: Uuid) -> Result<(), Refusal> {
    const STOP: &str = "mutation StopModelLoad($copy:ID!,$loadJob:ID,$waiter:ID){stopModelLoad(copy:$copy,loadJob:$loadJob,waiter:$waiter)}";
    let result = query(
        hub,
        ("StopModelLoad", STOP, "stopModelLoad"),
        json!({"copy":copy,"loadJob":job,"waiter":waiter}),
    )
    .await?;
    if result == true {
        Ok(())
    } else {
        Err(Refusal::HUB)
    }
}

// Replay only when schema validation rejected the new fields before the
// mutation ran. Execution errors and partial answers may already own a load.
fn legacy_route(reply: &Value) -> bool {
    reply["data"].is_null()
        && reply["errors"].as_array().is_some_and(|errors| {
            !errors.is_empty()
                && errors.iter().all(|e| {
                    let m = e["message"].as_str().unwrap_or_default();
                    e["path"].is_null()
                        && (m.starts_with(
                            "Unknown argument \"waiter\" on field \"routeModelRequest\"",
                        ) || m
                            .starts_with("Unknown field \"loadJob\" on type \"ModelAddressRoute\"")
                            || m.starts_with(
                                "Unknown field \"step\" on type \"ModelAddressRoute\"",
                            ))
                })
        })
}

async fn poll(hub: &Hub, mut variables: Value) -> Result<Value, Refusal> {
    let request =
        json!({ "operationName":"RouteModelRequest","query":ROUTE,"variables":variables });
    let (mut reply, error) = hub.send_raw(&request).await.map_err(|_| Refusal::HUB)?;
    if error.is_some() {
        if !legacy_route(&reply) {
            return Err(Refusal::HUB);
        }
        variables
            .as_object_mut()
            .ok_or(Refusal::HUB)?
            .remove("waiter");
        return query(
            hub,
            ("RouteModelRequest", LEGACY_ROUTE, "routeModelRequest"),
            variables,
        )
        .await;
    }
    reply
        .get_mut("data")
        .and_then(|data| data.get_mut("routeModelRequest"))
        .map(Value::take)
        .ok_or(Refusal::HUB)
}

pub(super) async fn route(
    hub: &Hub,
    model: &str,
    node: Option<&str>,
    (wait, refresh, waiter): (u16, bool, Uuid),
) -> Result<Poll, Refusal> {
    let data = poll(
        hub,
        json!({ "model": model, "node": node, "wait": wait,"refresh":refresh, "waiter":waiter }),
    )
    .await?;
    if let Some(code) = data["code"].as_str() {
        return Err(match code {
            "model_unknown" => Refusal::MODEL_UNKNOWN,
            "no_validated_copy" => Refusal::NO_COPY,
            "endpoint_unsupported" => Refusal::UNSUPPORTED,
            "node_unknown" => Refusal::NODE_UNKNOWN,
            "node_ambiguous" => Refusal::NODE_AMBIGUOUS,
            "node_remote" => Refusal::NODE_REMOTE,
            "node_off" => Refusal::NODE_OFF,
            "policy_stops" => Refusal::POLICY_STOPS,
            "load_failed" => Refusal::LOAD_FAILED,
            "memory_busy" => Refusal::BUSY,
            "does_not_fit" => Refusal::FIT,
            "wait_refused" => Refusal::WAIT,
            _ => Refusal::NODE,
        });
    }
    if data["load"] == "loading" {
        return serde_json::from_value(data)
            .map(Poll::Loading)
            .map_err(|_| Refusal::HUB);
    }
    if data["load"] != "ready" && data["load"] != "active" {
        return Err(Refusal::LOAD_FAILED);
    }
    serde_json::from_value(data)
        .map(Poll::Ready)
        .map_err(|_| Refusal::NODE)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_route_only_retries_unsupported_fields_before_execution() {
        let mut reply = json!({"errors":[
            {"message":"Unknown argument \"waiter\" on field \"routeModelRequest\" of type \"RuntimeMutation\"."},
            {"message":"Unknown field \"step\" on type \"ModelAddressRoute\"."},
            {"message":"Unknown field \"loadJob\" on type \"ModelAddressRoute\"."}
        ]});
        assert!(legacy_route(&reply));
        reply["data"] = json!({"routeModelRequest":null});
        assert!(!legacy_route(&reply));
        reply["data"] = Value::Null;
        reply["errors"][0]["path"] = json!(["routeModelRequest"]);
        assert!(!legacy_route(&reply));
        reply["errors"][0] =
            json!({"message":"Unknown field \"stepCount\" on type \"ModelAddressRoute\"."});
        assert!(!legacy_route(&reply));
    }

    #[test]
    fn legacy_receipts_keep_ids_counts_and_drop_counts() {
        let mut request = json!({"records":[
            {"id":"first","decodeMs":344,"outputTokens":22},
            {"id":"second","outcome":"failed"},
            {"id":"third","decodeMs":310,"outputTokens":19}
        ],"dropped":2});
        assert!(without_timings(&mut request));
        assert_eq!(
            request,
            json!({"records":[
            {"id":"first","outputTokens":22},
            {"id":"second","outcome":"failed"},
            {"id":"third","outputTokens":19}
        ],"dropped":2})
        );
        assert!(!without_timings(&mut request));
    }
}
