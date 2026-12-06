use std::net::{IpAddr, Ipv4Addr};

use chrono::{TimeDelta, TimeZone as _};

use super::*;
use crate::{
    clock::FixedClock,
    fleet::sessions::{Live, Presented as SessionPresented},
};

fn binding() -> Binding {
    Binding {
        account: Uuid::from_u128(100).into(),
        token: Uuid::from_u128(101).into(),
        token_kind: TokenKind::Login,
        lease: Uuid::from_u128(102),
        generation: NonZeroU32::MIN,
        node: Uuid::from_u128(103).into(),
        access: Access::Holder,
        client: ClientAddr(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))),
    }
}

fn time() -> DateTime<Utc> {
    Utc.timestamp_opt(1_788_000_000, 0).single().unwrap()
}

fn present<'a>(ticket: &'a Issued, binding: Binding) -> Presented<'a> {
    Presented {
        token: ticket.token(),
        path: PATH,
        client: binding.client,
    }
}

#[tokio::test]
async fn screen_ticket_carries_exact_authority_and_is_single_use() {
    let live = Live::default();
    let tickets = live.device_screens();
    let expected = binding();
    let now = time();
    let clock = FixedClock(now);
    let ticket = tickets.issue(expected, now, now + LIFETIME).unwrap();
    let (first, second) = tokio::join!(
        tickets.redeem(present(&ticket, expected), &clock, async |bound| bound
            == expected),
        tickets.redeem(present(&ticket, expected), &clock, async |bound| bound
            == expected),
    );
    assert!(
        matches!((first, second), (Ok(value), Err(Refused)) | (Err(Refused), Ok(value)) if value == expected)
    );
}

#[tokio::test]
async fn screen_ticket_rechecks_authority_and_burns_on_wrong_address_or_tunnel() {
    let live = Live::default();
    let tickets = live.device_screens();
    let expected = binding();
    let now = time();
    let clock = FixedClock(now);
    let deadline = now + TimeDelta::seconds(5);
    let expired = tickets.issue(expected, now, deadline).unwrap();
    assert_eq!(expired.expires_at(), deadline);
    assert_eq!(
        tickets
            .redeem(
                present(&expired, expected),
                &FixedClock(deadline),
                async |_| true
            )
            .await,
        Err(Refused)
    );
    let released = tickets.issue(expected, now, deadline).unwrap();
    assert_eq!(
        tickets
            .redeem(present(&released, expected), &clock, async |_| false)
            .await,
        Err(Refused)
    );
    let wrong_address = tickets.issue(expected, now, deadline).unwrap();
    let presentation = Presented {
        client: ClientAddr(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 2))),
        ..present(&wrong_address, expected)
    };
    assert_eq!(
        tickets.redeem(presentation, &clock, async |_| true).await,
        Err(Refused)
    );
    assert_eq!(
        tickets
            .redeem(present(&wrong_address, expected), &clock, async |_| true)
            .await,
        Err(Refused)
    );
    let terminal = tickets.issue(expected, now, deadline).unwrap();
    assert!(matches!(
        live.redeem(
            SessionPresented::terminal(terminal.token(), expected.client),
            now
        ),
        Err(Refused)
    ));
    assert_eq!(
        tickets
            .redeem(present(&terminal, expected), &clock, async |_| true)
            .await,
        Err(Refused)
    );
}
