//! SEC-011: the context, the host comparison and the plaintext frame of a host-bound secret.

use proptest::prelude::*;

use crate::fleet::credentials::{
    Error, Secret,
    host::{self, frame, permits, unframe},
};
use crate::ids::DeviceId;

const DEVICE: &str = "0190a000-0000-7000-8002-00000000000a";
const KIND: &str = "vnc_password";

fn device() -> DeviceId {
    DEVICE.parse().unwrap()
}

#[test]
fn sec_011_context_names_the_device_and_kind_under_its_own_prefix() {
    assert_eq!(
        host::context(device(), KIND),
        b"credentials.secrets.host:0190a000-0000-7000-8002-00000000000a:vnc_password"
    );
}

#[test]
fn sec_011_the_host_text_counts_but_not_its_letter_case() {
    assert!(permits("NAS.home.lan", "nas.HOME.lan"));
    assert!(permits("10.10.0.21", "10.10.0.21"));
    assert!(!permits("10.10.0.21", "10.10.0.210"));
    assert!(!permits("nas.home.lan", "nas.home.lan."));
    assert!(!permits("nas.home.lan", "203.0.113.9"));
}

#[test]
fn sec_011_a_truncated_frame_is_malformed() {
    for plain in [&b""[..], b"\x00", b"\x00\x05abc", b"\xff\xff"] {
        assert!(matches!(unframe(plain), Err(Error::Malformed)), "{plain:?}");
    }
    assert!(matches!(unframe(b"\x00\x01\xff"), Err(Error::Malformed)));
}

proptest! {
    #[test]
    fn sec_011_a_frame_round_trips(
        host in ".{0,300}",
        bytes in proptest::collection::vec(any::<u8>(), 0..256),
    ) {
        let framed = frame(&host, &Secret::new(bytes.clone())).unwrap();
        let (bound, secret) = unframe(framed.expose()).unwrap();
        prop_assert_eq!(bound, host.as_str());
        prop_assert_eq!(secret.expose(), bytes.as_slice());
    }

    #[test]
    fn sec_011_any_bytes_give_a_frame_or_malformed(
        plain in proptest::collection::vec(any::<u8>(), 0..64),
    ) {
        match unframe(&plain) {
            Ok((bound, secret)) => {
                prop_assert_eq!(2 + bound.len() + secret.expose().len(), plain.len());
            }
            Err(error) => prop_assert!(matches!(error, Error::Malformed)),
        }
    }
}
