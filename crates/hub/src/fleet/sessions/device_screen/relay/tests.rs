use std::{
    net::{IpAddr, Ipv4Addr},
    num::NonZeroU16,
};

use daemon_core::device_screen::{Display, FrameReference, Orientation};

use super::*;
use crate::{
    fleet::{events::ClientAddr, sessions::device_screen::Access},
    ids::TokenId,
};

const CONFIG: &[u8] = &[0, 0, 0, 8, 1, 1, 66, 0, 30, 0xff, 0, 0];
const KEY: &[u8] = &[0, 0, 0, 7, 2, 0, 0, 0, 2, 0x65, 0x80];

fn binding() -> Binding {
    Binding {
        account: Uuid::from_u128(1).into(),
        token: TokenId::from(Uuid::from_u128(2)),
        token_kind: crate::fleet::access::TokenKind::Login,
        lease: Uuid::from_u128(3),
        generation: NonZeroU32::MIN,
        node: Uuid::from_u128(4).into(),
        access: Access::Holder,
        client: ClientAddr(IpAddr::V4(Ipv4Addr::LOCALHOST)),
    }
}

fn frame() -> ScreenFrame {
    ScreenFrame {
        reference: FrameReference {
            observation: Uuid::from_u128(5),
            generation: NonZeroU32::MIN,
            number: 1,
        },
        display: Display {
            width: NonZeroU16::new(600).unwrap(),
            height: NonZeroU16::new(900).unwrap(),
            orientation: Orientation::Portrait,
        },
    }
}

#[tokio::test]
async fn closed_and_replaced_screens_fence_their_own_generation() {
    let registry = Screens::default();
    let binding = binding();
    let scope = Scope::from(binding);
    let mut node = registry.attach(scope).unwrap();
    let viewers = node.viewers();
    let now = Instant::now();
    assert_eq!(node.publish(None, Arc::from(CONFIG), (now, 0)), Ok(()));
    assert!(
        registry
            .view(Binding {
                generation: NonZeroU32::new(2).unwrap(),
                ..binding
            })
            .is_err()
    );
    assert!(
        registry
            .view(Binding {
                node: Uuid::from_u128(99).into(),
                ..binding
            })
            .is_err()
    );
    let mut viewer = registry.view(binding).unwrap();
    assert_eq!(
        *viewers.borrow(),
        Audience {
            viewers: 1,
            joins: 1
        }
    );
    node.publish(None, Arc::from(CONFIG), (now, 1)).unwrap();
    node.publish(Some(frame()), Arc::from(KEY), (now, 1))
        .unwrap();
    assert_eq!(viewer.next().await.unwrap().bytes.as_ref(), CONFIG);
    assert_eq!(viewer.next().await.unwrap().frame, Some(frame()));
    let mut late = registry.view(binding).unwrap();
    assert_eq!(late.next().await.unwrap().bytes.as_ref(), CONFIG);

    let replacement = registry.attach(scope).unwrap();
    assert!(viewer.next().await.is_err());
    assert_eq!(
        node.publish(None, Arc::from(CONFIG), (now, 1)),
        Err(Refused)
    );
    drop(node);
    assert!(!*replacement.closed().borrow());
    registry.close(scope);
    assert!(*replacement.closed().borrow());
    assert!(registry.view(binding).is_err());
}

#[test]
fn replacing_a_viewer_changes_join_count_even_when_viewer_count_matches() {
    let registry = Screens::default();
    let binding = binding();
    let node = registry.attach(Scope::from(binding)).unwrap();
    let mut audience = node.viewers();
    let view = registry.view(binding).unwrap();
    assert_eq!(
        *audience.borrow_and_update(),
        Audience {
            viewers: 1,
            joins: 1
        }
    );
    drop(view);
    let _replacement = registry.view(binding).unwrap();
    assert_eq!(
        *audience.borrow(),
        Audience {
            viewers: 1,
            joins: 2
        }
    );
}
