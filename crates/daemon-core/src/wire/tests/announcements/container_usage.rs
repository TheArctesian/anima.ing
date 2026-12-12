//! The optional member completes or refuses the same K8 device batch as its other observations.

use serde_json::{Value, json};

use super::{BATCH, Batch, RefusalCode, device, now};

fn report(items: Vec<Value>) -> Value {
    json!({ "at": "2026-11-08T10:00:30Z", "items": items })
}

fn entry() -> Value {
    json!({
        "id": "a".repeat(64),
        "cpuPercent": 1.15,
        "memoryBytes": 9_007_199_254_740_991_u64,
        "memoryLimitBytes": null
    })
}

fn read(member: &str) -> Result<Option<Value>, RefusalCode> {
    let prefix = BATCH.trim_end().strip_suffix('}').unwrap();
    let input = format!(r#"{prefix},"containers":{member}}}"#);
    let batch: Batch = serde_json::from_str(&input).map_err(|_| RefusalCode::Malformed)?;
    let accepted = batch.check(device(), now())?;
    Ok(accepted.containers.map(|sample| json!(sample)))
}

#[test]
fn r820_absence_empty_and_nullable_memory_are_distinct_on_k8() {
    let old: Batch = serde_json::from_str(BATCH).unwrap();
    assert!(old.check(device(), now()).unwrap().containers.is_none());
    for sample in [report(vec![]), report(vec![entry()])] {
        assert_eq!(read(&sample.to_string()), Ok(Some(sample)));
    }
    assert_eq!(read("null"), Err(RefusalCode::Malformed));
    let sample = report(vec![entry()]).to_string();
    assert_eq!(read(&sample.replace("1.15", "115e-2")), read(&sample));
    assert_eq!(
        read(&sample.replace("1.15", "1.15000000000000001")),
        Err(RefusalCode::Malformed)
    );
}

#[test]
fn r820_rejects_unsafe_or_unbounded_resource_members() {
    for (field, value) in [
        ("id", json!("abcd")),
        ("id", json!("A".repeat(64))),
        ("cpuPercent", json!(100.01)),
        ("cpuPercent", json!(3.415)),
        ("memoryBytes", json!(9_007_199_254_740_992_u64)),
        ("memoryLimitBytes", json!(9_007_199_254_740_992_u64)),
        ("name", json!("not part of the measurement")),
    ] {
        let mut item = entry();
        item[field] = value;
        assert_eq!(
            read(&report(vec![item]).to_string()),
            Err(RefusalCode::Malformed),
            "{field}"
        );
    }
    assert_eq!(
        read(&report(vec![entry(), entry()]).to_string()),
        Err(RefusalCode::Malformed)
    );
    let large = format!(
        r#"{{"at":"2026-11-08T10:00:30Z","items":[{}]}}"#,
        " ".repeat(65_536)
    );
    assert_eq!(read(&large), Err(RefusalCode::Malformed));
    let items: Vec<Value> = (0..257)
        .map(|i| {
            let mut item = entry();
            item["id"] = json!(format!("{i:064x}"));
            item
        })
        .collect();
    assert_eq!(
        read(&report(items[..256].to_vec()).to_string())
            .unwrap()
            .unwrap()["items"]
            .as_array()
            .unwrap()
            .len(),
        256
    );
    assert_eq!(
        read(&report(items).to_string()),
        Err(RefusalCode::Malformed)
    );
}

#[test]
fn r820_container_sample_uses_k8_window_alignment_and_date_range() {
    for (at, expected) in [
        ("2026-11-08T10:00:31Z", Err(RefusalCode::Malformed)),
        ("2026-11-08T09:00:20Z", Err(RefusalCode::OutOfRange)),
        ("2026-11-08T10:01:40Z", Err(RefusalCode::OutOfRange)),
        ("2026-11-08T09:00:30Z", Ok(())),
        ("2026-11-08T10:01:30Z", Ok(())),
    ] {
        let mut sample = report(vec![]);
        sample["at"] = json!(at);
        assert_eq!(read(&sample.to_string()).map(|_| ()), expected, "{at}");
    }
}
