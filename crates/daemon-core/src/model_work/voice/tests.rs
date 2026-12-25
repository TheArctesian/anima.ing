use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::standing::{Refused, Standing, Stop};
use super::switch::{Agreed, AgreedFile, Switch};

fn at(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

#[test]
fn voc_045_the_standing_policy_applies_quiet_hours_in_their_own_zone_past_midnight() {
    let text = br#"{"version":2,"permitted":true,"memoryShare":60,
        "quietHours":{"start":"22:00","end":"07:00","zone":"Europe/Paris"}}"#;
    let policy = Standing::read(text).unwrap();
    // Paris is one hour ahead of UTC in winter.
    assert_eq!(policy.share(at("2026-12-25T20:59:00Z")), Ok(60));
    assert_eq!(
        policy.share(at("2026-12-25T21:00:00Z")),
        Err(Stop::QuietHours)
    );
    assert_eq!(
        policy.share(at("2026-12-26T05:59:00Z")),
        Err(Stop::QuietHours)
    );
    assert_eq!(policy.share(at("2026-12-26T06:00:00Z")), Ok(60));
}

#[test]
fn voc_045_a_refusal_of_the_hub_stops_voice_and_reads_back_the_same() {
    let policy = Standing::new(Some(Refused::Maintenance), 100, None);
    let text = serde_json::to_vec(&policy).unwrap();
    let read = Standing::read(&text).unwrap();
    assert_eq!(read, policy);
    assert_eq!(
        read.share(at("2026-12-25T12:00:00Z")),
        Err(Stop::Refused(Refused::Maintenance))
    );
}

#[test]
fn voc_045_a_policy_that_the_contract_does_not_have_is_no_policy() {
    for text in [
        r#"{"version":1,"permitted":true,"memoryShare":60,"quietHours":null}"#,
        r#"{"version":2,"permitted":true,"memoryShare":0,"quietHours":null}"#,
        r#"{"version":2,"permitted":true,"memoryShare":101,"quietHours":null}"#,
        r#"{"version":2,"permitted":false,"memoryShare":60,"quietHours":null}"#,
        r#"{"version":2,"permitted":true,"reason":"off_in_hub","memoryShare":60,"quietHours":null}"#,
        r#"{"version":2,"permitted":true,"memoryShare":60,"quietHours":null,"more":1}"#,
        r#"{"version":2,"permitted":true,"memoryShare":60,"quietHours":{"start":"07:00","end":"07:00","zone":"UTC"}}"#,
        r#"{"version":2,"permitted":true,"memoryShare":60,"quietHours":{"start":"22:00","end":"07:00","zone":"Moon/Base"}}"#,
        "60",
    ] {
        assert_eq!(Standing::read(text.as_bytes()), None, "{text}");
    }
}

fn agreed(name: &str, sha256: &str) -> Agreed {
    Agreed {
        copy: Uuid::from_u128(7),
        files: vec![AgreedFile {
            name: name.to_owned(),
            size_bytes: 5,
            sha256: sha256.to_owned(),
        }],
    }
}

#[test]
fn voc_022_a_switch_needs_a_job_and_exact_files() {
    let good = "a".repeat(64);
    let on = Switch::on(None, Some(agreed("model.gguf", &good)));
    assert_eq!(Switch::read(&serde_json::to_vec(&on).unwrap()), Some(on));
    assert!(Switch::off().holds());
    let (upper, short) = ("A".repeat(64), "a".repeat(63));
    for wrong in [
        Switch::on(None, None),
        Switch::on(None, Some(agreed("../model.gguf", &good))),
        Switch::on(None, Some(agreed("..", &good))),
        Switch::on(None, Some(agreed("model.gguf", &upper))),
        Switch::on(Some(agreed("model.gguf", &short)), None),
    ] {
        assert_eq!(
            Switch::read(&serde_json::to_vec(&wrong).unwrap()),
            None,
            "{wrong:?}"
        );
    }
    assert_eq!(
        Switch::read(br#"{"version":1,"on":false,"speech":null,"choice":null,"x":1}"#),
        None
    );
}
