//! Random and hostile bytes: the parser never panics, never accepts a frame over its limit and
//! never reads past what the length gives.

use anima_runner_channel::{
    frame::{self, FrameError, LARGEST},
    message::{decode_from_hub, decode_from_runner},
};
use proptest::prelude::*;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime")
}

const TYPES: [&str; 14] = [
    "hello",
    "welcome",
    "install",
    "start",
    "command",
    "stop",
    "forgetSignIn",
    "ack",
    "refreshAck",
    "ready",
    "events",
    "refresh",
    "ended",
    "ping",
];

proptest! {
    #[test]
    fn k12_4_3_random_bytes_never_panic_the_parser(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let _ = decode_from_hub(&bytes);
        let _ = decode_from_runner(&bytes);
    }

    #[test]
    fn k12_4_3_random_members_of_a_known_type_never_panic(
        kind in proptest::sample::select(&TYPES[..]),
        members in proptest::collection::btree_map("[a-zA-Z]{1,12}", any::<i64>(), 0..8),
    ) {
        let mut object = serde_json::Map::new();
        object.insert("type".into(), kind.into());
        for (name, value) in members {
            object.insert(name, value.into());
        }
        let bytes = serde_json::to_vec(&object).expect("json");
        let _ = decode_from_hub(&bytes);
        let _ = decode_from_runner(&bytes);
    }

    #[test]
    fn k12_4_3_a_header_is_trusted_only_up_to_one_mib(length in any::<u32>(), tail in proptest::collection::vec(any::<u8>(), 0..64)) {
        let mut wire = length.to_be_bytes().to_vec();
        wire.extend_from_slice(&tail);
        let read = runtime().block_on(frame::read(&mut &wire[..]));
        let length = usize::try_from(length).expect("fits");
        match read {
            Ok(Some(body)) => prop_assert!(body.len() == length && length <= tail.len()),
            Ok(None) => prop_assert!(false, "a header was there"),
            Err(FrameError::Empty) => prop_assert_eq!(length, 0),
            Err(FrameError::TooLarge) => prop_assert!(length > LARGEST),
            Err(FrameError::Truncated) => prop_assert!(length > tail.len() && length <= LARGEST),
            Err(FrameError::Io(_)) => prop_assert!(false, "no I/O error from a slice"),
        }
    }

    #[test]
    fn k12_4_3_any_split_of_a_stream_reads_the_same_frames(bodies in proptest::collection::vec(proptest::collection::vec(any::<u8>(), 1..200), 1..6), cut in 1_usize..16) {
        let wire = runtime().block_on(async {
            let mut wire = Vec::new();
            for body in &bodies {
                frame::write(&mut wire, body).await.expect("written");
            }
            wire
        });
        let read = runtime().block_on(async move {
            let (mut client, mut server) = tokio::io::duplex(cut);
            let writer = tokio::spawn(async move {
                tokio::io::AsyncWriteExt::write_all(&mut client, &wire).await.expect("written");
            });
            let mut read = Vec::new();
            while let Some(body) = frame::read(&mut server).await.expect("read") {
                read.push(body.to_vec());
            }
            writer.await.expect("joined");
            read
        });
        prop_assert_eq!(read, bodies);
    }
}
