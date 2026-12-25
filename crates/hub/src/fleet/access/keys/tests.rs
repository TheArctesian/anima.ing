//! The pure API key rules: the expiry bounds at a given time, the fields to fix and the
//! permissions (D-23, R-335). The stored and served behaviour is in the `it` crate
//! (`tests/it/api_keys/`).

use chrono::{DateTime, Months, TimeDelta, TimeZone, Utc};

use super::{
    Wanted,
    rules::{Draft, draft},
};
use crate::fleet::access::{MadeFor, Permission, Scope};

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2030, 2, 28, 12, 0, 0).unwrap()
}

fn wanted(name: &str, expires_at: DateTime<Utc>) -> Wanted {
    Wanted {
        name: name.to_owned(),
        scope: Scope::Read,
        made_for: MadeFor::User,
        permissions: Vec::new(),
        expires_at,
    }
}

fn drafted(name: &str, expires_at: DateTime<Utc>) -> Result<Draft, Vec<&'static str>> {
    draft(&wanted(name, expires_at), [5; 32], now())
        .map_err(|fields| fields.iter().map(|field| field.field).collect())
}

fn ok(name: &str, expires_at: DateTime<Utc>) -> Draft {
    drafted(name, expires_at).unwrap_or_else(|fields| panic!("{name:?}: {fields:?}"))
}

#[test]
fn d_23_the_expiry_is_after_now_and_at_most_one_calendar_year_away() {
    let year = Utc.with_ymd_and_hms(2031, 2, 28, 12, 0, 0).unwrap();
    assert_eq!(now().checked_add_months(Months::new(12)), Some(year));
    for allowed in [now() + TimeDelta::microseconds(1), year] {
        assert_eq!(ok("k", allowed).expires_at, allowed);
    }
    for refused in [
        now(),
        now() - TimeDelta::days(1),
        year + TimeDelta::microseconds(1),
        DateTime::<Utc>::MAX_UTC,
    ] {
        assert_eq!(
            drafted("k", refused).err(),
            Some(vec!["expiresAt"]),
            "{refused}"
        );
    }
}

/// From 29 February the year runs to 28 February: chrono clamps the month's last day.
#[test]
fn d_23_a_key_made_on_29_february_lasts_until_28_february() {
    let leap = Utc.with_ymd_and_hms(2028, 2, 29, 12, 0, 0).unwrap();
    let year = Utc.with_ymd_and_hms(2029, 2, 28, 12, 0, 0).unwrap();
    let expiring = |at| draft(&wanted("k", at), [5; 32], leap).map(|key| key.expires_at);
    assert_eq!(expiring(year).ok(), Some(year));
    assert!(expiring(year + TimeDelta::microseconds(1)).is_err());
}

#[test]
fn d_23_every_field_to_fix_is_listed() {
    let fields = drafted("", now()).err();
    assert_eq!(fields, Some(vec!["name", "expiresAt"]));
}

#[test]
fn r_335_only_a_write_key_holds_a_permission_and_each_is_kept_once() {
    let later = now() + TimeDelta::days(1);
    let mut input = wanted("w", later);
    input.permissions = vec![Permission::DevicePolicy, Permission::DevicePolicy];
    input.scope = Scope::Write;
    let key = draft(&input, [1; 32], now()).unwrap_or_else(|_| panic!("valid"));
    assert_eq!(key.permissions, [Permission::DevicePolicy]);

    input.scope = Scope::Read;
    assert_eq!(
        draft(&input, [1; 32], now()).err().map(|f| f[0].field),
        Some("permissions")
    );
    assert!(drafted("none", later).is_ok_and(|key| key.permissions.is_empty()));
}
