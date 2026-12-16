use super::*;
use crate::model_address::upstream::full;

#[test]
fn rtr_039_last_slot_cancel_and_reuse() {
    let queue = Requests::default();
    let first = Uuid::new_v4();
    let ticket = queue.begin(Some(first), 120).unwrap();
    let other: Vec<_> = (1..WAITERS)
        .map(|_| queue.begin(None, 120).unwrap())
        .collect();
    assert_eq!(queue.begin(None, 120).err().unwrap().code, "queue_full");
    let copy = Uuid::new_v4();
    ticket.loading(Some("fixture".into()), Some(copy));
    let status = queue.status(first, false).unwrap();
    assert_eq!(status["stage"], "loading");
    assert_eq!(status["copy"], json!(copy));
    assert_eq!(status["node"], "fixture");
    assert_eq!(queue.status(first, true).unwrap()["stage"], "cancelled");
    let replacement = queue.begin(None, 120).unwrap();
    assert!(queue.status(replacement.id, false).is_err());
    assert_eq!(
        queue.begin(Some(first), 120).err().unwrap().code,
        "request_known"
    );
    drop((other, ticket, replacement));
    assert_eq!(queue.entries().len(), 1);
}

#[test]
fn rtr_039_expires_status_and_keeps_running_requests() {
    let queue = Requests::default();
    let active: Vec<_> = (0..CAPACITY)
        .map(|_| {
            let t = queue.begin(Some(Uuid::new_v4()), 120).unwrap();
            t.ready("node", Uuid::new_v4());
            t
        })
        .collect();
    assert_eq!(
        queue.begin(Some(Uuid::new_v4()), 120).err().unwrap().code,
        "queue_full"
    );
    let first = active[0].id;
    active[0].fail(Refusal::TIMEOUT);
    assert_eq!(queue.status(first, false).unwrap()["code"], "wait_timeout");
    let new = queue.begin(Some(Uuid::new_v4()), 120).unwrap();
    assert!(queue.status(first, false).is_err());
    assert!(queue.status(active[1].id, false).is_ok());
    new.fail(Refusal::TIMEOUT);
    queue.entries().get_mut(&new.id).unwrap().ended = Some(Instant::now() - KEEP);
    let reused = queue.begin(Some(new.id), 120).unwrap();
    drop(new);
    assert_eq!(queue.status(reused.id, false).unwrap()["stage"], "queued");
}

#[tokio::test]
async fn rtr_031_status_is_separate_and_cancellation_ends_the_stream() {
    let requests = Requests::default();
    let id = Uuid::new_v4();
    let ticket = requests.begin(Some(id), 10).unwrap();
    let copy = Uuid::new_v4();
    ticket.ready("node", copy);
    let response = ticket.observe(full("reply"));
    let raw = response.collect().await.unwrap().to_bytes();
    assert_eq!(&raw[..], b"reply");
    assert_eq!(requests.status(id, true).unwrap()["stage"], "done");

    let streaming = Uuid::new_v4();
    let ticket = requests.begin(Some(streaming), 10).unwrap();
    let mut body = ticket.observe(full("not sent after cancel"));
    assert_eq!(
        requests.status(streaming, true).unwrap()["stage"],
        "cancelled"
    );
    assert!(body.frame().await.unwrap().is_err());
    assert_eq!(
        requests.status(streaming, false).unwrap()["stage"],
        "cancelled"
    );
}
