//! The schedule of a source as the schedule of a bot (THR-266): what fits, and what stays behind.

use crate::fleet::bots::import::tests::{at, every};
use crate::fleet::bots::import::timing::{left_out, schedule, zone};
use crate::fleet::bots::model::Weekday;

const ALL: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

#[test]
fn thr_292_a_cron_line_fits_when_it_is_one_time_on_days_or_every_n_hours() {
    let utc = |text: &str| schedule(text, "UTC");
    assert_eq!(utc("0 9 * * *"), at("09:00", &ALL, "UTC"));
    assert_eq!(
        utc("5 17 * * MON-FRI"),
        at(
            "17:05",
            &[
                Weekday::Monday,
                Weekday::Tuesday,
                Weekday::Wednesday,
                Weekday::Thursday,
                Weekday::Friday
            ],
            "UTC"
        )
    );
    assert_eq!(
        utc("0 8 * * 0,6"),
        at("08:00", &[Weekday::Saturday, Weekday::Sunday], "UTC")
    );
    assert_eq!(utc("0 8 * * 7"), at("08:00", &[Weekday::Sunday], "UTC"));
    assert_eq!(
        utc("0 8 * * 5-7"),
        at(
            "08:00",
            &[Weekday::Friday, Weekday::Saturday, Weekday::Sunday],
            "UTC"
        )
    );
    assert_eq!(utc("0 */4 * * *"), every(4, "UTC"));
    assert_eq!(utc("30 * * * *"), every(1, "UTC"));
    for text in [
        "*/15 * * * *",
        "0 9 1 * *",
        "0 9 * 1 *",
        "0 8,17 * * *",
        "0 9 * * */2",
        "0 24 * * *",
        "60 9 * * *",
        "0 */0 * * *",
        "@daily",
        "",
    ] {
        assert_eq!(utc(text), None, "{text}");
    }
}

#[test]
fn thr_292_an_rrule_fits_when_a_bot_can_keep_it() {
    let tokyo = |text: &str| schedule(text, "Asia/Tokyo");
    assert_eq!(
        tokyo("FREQ=DAILY;BYHOUR=6;BYMINUTE=45"),
        at("06:45", &ALL, "Asia/Tokyo")
    );
    assert_eq!(
        tokyo("RRULE:FREQ=WEEKLY;BYDAY=SU;BYHOUR=20"),
        at("20:00", &[Weekday::Sunday], "Asia/Tokyo")
    );
    assert_eq!(
        tokyo("DTSTART:20260101T000000Z\nRRULE:FREQ=HOURLY;INTERVAL=12"),
        every(12, "Asia/Tokyo")
    );
    for text in [
        "FREQ=DAILY;INTERVAL=2;BYHOUR=6",
        "FREQ=WEEKLY;BYDAY=MO",
        "FREQ=MONTHLY;BYHOUR=1",
        "FREQ=HOURLY;COUNT=3",
        "FREQ=HOURLY;INTERVAL=169",
    ] {
        assert_eq!(tokyo(text), None, "{text}");
    }
}

#[test]
fn thr_292_a_phrase_of_hours_or_a_weekday_fits() {
    let tokyo = |text: &str| schedule(text, "Asia/Tokyo");
    assert_eq!(tokyo("every 2h"), every(2, "Asia/Tokyo"));
    assert_eq!(tokyo("Every 3 hours"), every(3, "Asia/Tokyo"));
    assert_eq!(tokyo("every hour"), every(1, "Asia/Tokyo"));
    assert_eq!(
        tokyo("every monday 9am"),
        at("09:00", &[Weekday::Monday], "Asia/Tokyo")
    );
    assert_eq!(
        tokyo("every friday at 12:30pm"),
        at("12:30", &[Weekday::Friday], "Asia/Tokyo")
    );
    assert_eq!(tokyo("every day at 12am"), at("00:00", &ALL, "Asia/Tokyo"));
    assert_eq!(tokyo("daily 17:00"), at("17:00", &ALL, "Asia/Tokyo"));
    assert_eq!(
        tokyo("every weekday 7am"),
        at("07:00", &ALL[..5], "Asia/Tokyo")
    );
    for text in [
        "every 0h",
        "every monday",
        "every monday 13pm",
        "every 2 days",
        "tomorrow",
        "every day at 9",
    ] {
        assert_eq!(tokyo(text), None, "{text}");
    }
}

#[test]
fn thr_292_a_schedule_that_stays_behind_is_named_only_when_it_is_plain() {
    assert_eq!(left_out("0 9 1 * *"), "schedule 0 9 1 * *");
    assert_eq!(
        left_out("FREQ=MONTHLY;BYMONTHDAY=1"),
        "schedule FREQ=MONTHLY;BYMONTHDAY=1"
    );
    assert_eq!(left_out("every \"$(curl x)\""), "schedule");
    assert_eq!(left_out(&"1".repeat(65)), "schedule");
    assert_eq!(zone("Europe/Berlin").as_deref(), Some("Europe/Berlin"));
    assert_eq!(zone("Mars/Base"), None);
}
