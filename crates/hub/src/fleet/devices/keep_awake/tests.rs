use daemon_core::wire::{KeepAwakeMode as Mode, KeepAwakeState as State};
use sqlx::PgPool;

use super::{KeepAwake, record, store};
use crate::ids::DeviceId;

#[test]
fn only_a_device_that_hosts_applications_is_awake_by_default_and_a_choice_always_wins() {
    for (chosen, hosts_applications, effective) in [
        (None, false, Mode::Never),
        (None, true, Mode::OnMains),
        (Some(Mode::Never), true, Mode::Never),
        (Some(Mode::Always), false, Mode::Always),
        (Some(Mode::OnMains), false, Mode::OnMains),
    ] {
        let setting = KeepAwake {
            chosen,
            hosts_applications,
            state: None,
        };
        assert_eq!(setting.effective(), effective, "{setting:?}");
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a_choice_and_the_reports_of_the_daemon_do_not_overwrite_each_other(pool: PgPool) {
    let device: DeviceId = "0190a000-0000-7000-8002-000000000001".parse().unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let told = record(&mut conn, device, (None, false)).await.unwrap();
    assert_eq!(told, None, "a daemon that does not take the setting");
    assert_eq!(store::of(&pool, &[device]).await.unwrap(), []);

    let told = record(&mut conn, device, (Some(State::Off), true)).await;
    assert_eq!(told.unwrap(), Some(Mode::OnMains));
    for mode in [Mode::Never, Mode::OnMains, Mode::Always] {
        let setting = store::choose(&mut conn, device, Some(mode)).await.unwrap();
        assert_eq!(setting.state, Some(State::Off), "the report stays");
        for state in [
            State::Held,
            State::HeldIdle,
            State::Off,
            State::OnBattery,
            State::PowerUnknown,
            State::Unavailable,
            State::Unsupported,
            State::Off,
        ] {
            let told = record(&mut conn, device, (Some(state), true)).await;
            assert_eq!(told.unwrap(), Some(mode));
            let kept = store::of(&pool, &[device]).await.unwrap()[0].1;
            assert_eq!((kept.chosen, kept.state), (Some(mode), Some(state)));
        }
    }
    let default = store::choose(&mut conn, device, None).await.unwrap();
    assert_eq!(default.effective(), Mode::OnMains);
    record(&mut conn, device, (None, false)).await.unwrap();
    let kept = store::of(&pool, &[device]).await.unwrap()[0].1;
    assert_eq!(kept, KeepAwake::default(), "an older daemon came back");
}
