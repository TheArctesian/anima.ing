//! What the client gets for its ticket (K4 Section 15.1).

use std::time::Duration;

use sqlx::PgPool;

use super::super::{Asked, HubReason, open};
use super::bench::{Bench, CLIENT, bench, hub_reason, viewer};
use crate::{
    fleet::{
        events::Operator,
        sessions::{
            Error, Missing, Presented, Redeemed,
            tests::fixture::{address, now, operator},
        },
    },
    ids::OperatorId,
};

fn through_the_hub(bench: &Bench) -> Redeemed {
    let presented = Presented {
        path: "/tunnel",
        ..Presented::terminal(&bench.token, address(CLIENT))
    };
    bench
        .live
        .redeem(presented, now())
        .expect("the ticket is still good")
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn drs_011_the_ticket_of_an_offer_still_opens_the_tunnel_of_the_hub(pool: PgPool) {
    let bench = bench(&pool).await;
    let mut shown = bench.offered().await;

    let redeemed = through_the_hub(&bench);

    assert!(
        shown.hears().await.is_none(),
        "the hub closes the stream of the offer"
    );
    drop(redeemed);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_1_only_the_one_who_started_the_session_gets_its_address(pool: PgPool) {
    let bench = bench(&pool).await;
    let missing = |result: Result<_, Error>| matches!(result, Err(Error::NotFound(Missing::Session(id))) if id == bench.session);

    assert!(missing(
        bench.asked_from(address("fd41:4e49:4d41::9")).await
    ));
    let other = Operator {
        id: "0190a000-0000-7000-8003-0000000000ff"
            .parse::<OperatorId>()
            .unwrap(),
        ..operator()
    };
    let asked = Asked {
        session: bench.session,
        operator: &other,
        client: address(CLIENT),
        viewer: &viewer(),
    };
    assert!(missing(open(bench.direct.clone(), asked).await));

    let _shown = bench.offered().await;
    assert!(
        missing(bench.asked_from(address(CLIENT)).await),
        "one offer at a time for one ticket"
    );
    drop(through_the_hub(&bench));
    assert!(
        missing(bench.asked_from(address(CLIENT)).await),
        "a ticket that was used"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_1_a_link_that_refuses_leaves_the_ticket_good(pool: PgPool) {
    let bench = bench(&pool).await;
    for (word, reason) in [
        ("refused", HubReason::NotSupported),
        ("bad_request", HubReason::NotSupported),
        ("not_connected", HubReason::NotAnswered),
        ("closed", HubReason::NotAnswered),
        // The device closed before it gave an address.
        ("ok", HubReason::NotAnswered),
    ] {
        assert_eq!(hub_reason(&bench.answered(word).await), reason, "{word}");
    }
    drop(through_the_hub(&bench));
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn k4_15_1_a_device_that_does_not_answer_is_not_asked_again(pool: PgPool) {
    let mut bench = bench(&pool).await;
    bench.direct.address_wait = Duration::from_millis(100);
    let (way, (_stream, _)) = tokio::join!(bench.asked(), bench.dialled());
    assert_eq!(hub_reason(&way), HubReason::NotAnswered);

    // Nobody serves the socket now, so a second request would take the whole wait.
    bench.direct.address_wait = Duration::from_secs(60);
    assert_eq!(hub_reason(&bench.asked().await), HubReason::NotAnswered);
    drop(through_the_hub(&bench));
}
