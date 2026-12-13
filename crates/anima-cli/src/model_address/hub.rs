use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::hub::Hub;
use crate::model_library::held_key::Fetched;

use super::documents::{ModelAddressModels, model_address_models};
use super::policy::Refusal;

const KEY: &str = "query ModelAddressKey { modelAddressKey { version value previousEndsAt } }";
const ROUTE: &str = "mutation RouteModelRequest($model:String!, $node:String, $wait:Int!, $refresh:Boolean) { routeModelRequest(model:$model,node:$node,wait:$wait,refresh:$refresh) { copy node { id name } server load engine choice code retryAfter resolved { model tag copy } } }";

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
    let answer = query(
        hub,
        ("ReportModelUse", DOCUMENT, "reportModelUse"),
        json!({ "records": records, "dropped": dropped }),
    )
    .await?;
    if answer != Value::Bool(true) {
        return Err(Refusal::HUB);
    }
    Ok(())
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

pub(super) async fn route(
    hub: &Hub,
    model: &str,
    node: Option<&str>,
    (wait, refresh): (u16, bool),
) -> Result<Route, Refusal> {
    let data = query(
        hub,
        ("RouteModelRequest", ROUTE, "routeModelRequest"),
        json!({ "model": model, "node": node, "wait": wait,"refresh":refresh }),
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
        return Err(Refusal::BUSY);
    }
    if data["load"] != "ready" && data["load"] != "active" {
        return Err(Refusal::LOAD_FAILED);
    }
    serde_json::from_value(data).map_err(|_| Refusal::NODE)
}
