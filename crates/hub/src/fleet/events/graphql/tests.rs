use std::{sync::Arc, time::Duration};

use async_graphql::{
    EmptyMutation, Object, Request, Response, Schema,
    futures_util::{Stream, StreamExt as _},
};
use chrono::{DateTime, TimeZone as _, Utc};
use uuid::Uuid;

use super::{Subscription, event_filter, next_event, paging};
use crate::{
    clock::{Clock, FixedClock},
    fleet::events::{
        Bus, EventSummary, Severity, Signal, Source,
        graphql::EventFilterInput,
        page::{Position, encode_cursor},
        retention::Log,
    },
    ids::EventId,
};

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2030, 5, 5, 12, 0, 0).unwrap()
}

fn event(severity: Severity, message: &str) -> EventSummary {
    EventSummary {
        id: EventId::from(Uuid::now_v7()),
        at: now(),
        severity,
        source: Source::Check,
        device: None,
        message: message.to_owned(),
        actor: Some(crate::fleet::events::ActorKind::Hub),
    }
}

#[test]
fn api_006_paging_takes_the_k1_default_and_refuses_bad_sizes_and_cursors() {
    assert_eq!(paging(Log::Events, None, None), Ok((100, None)));
    assert_eq!(paging(Log::Audit, Some(7), None), Ok((7, None)));
    let position = Position {
        at: now(),
        id: Uuid::now_v7(),
    };
    let cursor = encode_cursor(Log::Audit, position);
    assert_eq!(
        paging(Log::Audit, Some(1), Some(&cursor)),
        Ok((1, Some(position)))
    );
    for first in [0, 201] {
        let refused = paging(Log::Events, Some(first), None).unwrap_err();
        assert_eq!(refused.field, "first");
    }
    let refused = paging(Log::Events, Some(1), Some(&cursor)).unwrap_err();
    assert_eq!(refused.field, "after");
}

#[test]
fn log_011_the_search_text_is_trimmed_blank_means_none_and_200_characters_is_the_most() {
    let with_text = |text: String| {
        event_filter(EventFilterInput {
            text: Some(text),
            ..EventFilterInput::default()
        })
    };
    assert_eq!(
        with_text("  nas ".into()).unwrap().text.as_deref(),
        Some("nas")
    );
    assert_eq!(with_text("   ".into()).unwrap().text, None);
    assert!(with_text("é".repeat(200)).is_ok());
    assert_eq!(with_text("é".repeat(201)).unwrap_err().field, "filter.text");
}

struct Root;

#[Object]
impl Root {
    async fn ready(&self) -> bool {
        true
    }
}

fn schema(bus: &Bus) -> Schema<Root, EmptyMutation, Subscription> {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now()));
    Schema::build(Root, EmptyMutation, Subscription)
        .data(bus.clone())
        .data(clock)
        .finish()
}

async fn next(stream: &mut (impl Stream<Item = Response> + Unpin)) -> Response {
    tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .expect("a response in time")
        .expect("the stream is open")
}

#[tokio::test]
async fn api_003_event_added_needs_a_signed_in_operator() {
    let bus = Bus::new(16);
    let query = "subscription { eventAdded { message } }";
    let mut stream = schema(&bus).execute_stream(Request::new(query)).boxed();
    let response = next(&mut stream).await;
    assert_eq!(response.errors.len(), 1, "{response:?}");
    let code = response.errors[0]
        .extensions
        .as_ref()
        .and_then(|extensions| extensions.get("code"))
        .cloned();
    assert_eq!(code, Some(async_graphql::Value::from("UNAUTHENTICATED")));
}

#[tokio::test]
async fn log_010_a_lagging_subscriber_skips_to_the_newest_events_and_ends_with_the_bus() {
    let bus = Bus::new(1);
    let receiver = bus.subscribe();
    bus.publish(Signal::Event(event(Severity::Error, "oldest")));
    bus.publish(Signal::Event(event(Severity::Error, "newest")));
    drop(bus);
    let (node, receiver) = next_event(receiver, Severity::Info).await.unwrap();
    assert_eq!(node.text(), "newest");
    assert!(next_event(receiver, Severity::Info).await.is_none());
}
