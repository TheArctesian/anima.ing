use super::*;
#[test]
fn one_request_uuid_only() {
    let mut headers = hyper::HeaderMap::new();
    assert!(requested(&headers).unwrap().is_none());
    let id = Uuid::new_v4();
    headers.insert("anima-request", id.to_string().parse().unwrap());
    assert_eq!(requested(&headers).unwrap(), Some(id));
    headers.append("anima-request", id.to_string().parse().unwrap());
    assert!(requested(&headers).is_err());
    headers.insert("anima-request", HeaderValue::from_static("wrong"));
    assert!(requested(&headers).is_err());
}
#[test]
fn bounded_wait() {
    let mut h = hyper::HeaderMap::new();
    assert_eq!(seconds(&h).ok(), Some(120));
    assert_eq!(
        seconds(&super::super::chat::local_headers()).ok(),
        Some(900)
    );
    for bad in ["-1", "+2", "1.5", "", "901", "999999999"] {
        h.insert("anima-wait", HeaderValue::from_static(bad));
        assert!(seconds(&h).is_err());
    }
    h.insert("anima-wait", HeaderValue::from_static("0"));
    assert_eq!(seconds(&h).ok(), Some(0));
    h.append("anima-wait", HeaderValue::from_static("900"));
    assert!(seconds(&h).is_err());
}
