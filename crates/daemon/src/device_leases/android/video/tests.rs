use super::*;

const PARAMETERS: &[u8] = &[
    0, 0, 0, 1, 0x67, 0x42, 0x80, 0x1f, 0xf4, 5, 0xa0, 0x50, 0xf5, 0x48, 0, 0, 1, 0x68, 5,
];
const KEY_AND_DELTA: &[u8] = &[
    0, 0, 1, 0x65, 0x80, 0, 0, 0, 1, 0x65, 0x40, 0, 0, 1, 0x41, 0x80,
];

#[test]
fn sdk_recording_delivers_a_four_byte_config_and_complete_pictures() {
    let recording = [PARAMETERS, KEY_AND_DELTA].concat();
    let batch = normalize(&recording).unwrap();
    assert_eq!((batch.width.get(), batch.height.get()), (718, 1278));
    let [config, key, delta] = batch.packets.as_slice() else {
        panic!("expected three independent K4 packets")
    };
    assert_eq!(
        Packet::decode(config).unwrap(),
        Packet::Configuration(&[
            1, 0x42, 0x80, 0x1f, 0xff, 0xe1, 0, 10, 0x67, 0x42, 0x80, 0x1f, 0xf4, 5, 0xa0, 0x50,
            0xf5, 0x48, 1, 0, 2, 0x68, 5,
        ])
    );
    assert_eq!(
        Packet::decode(key).unwrap(),
        Packet::KeyFrame(&[0, 0, 0, 2, 0x65, 0x80, 0, 0, 0, 2, 0x65, 0x40])
    );
    assert_eq!(
        Packet::decode(delta).unwrap(),
        Packet::DeltaFrame(&[0, 0, 0, 2, 0x41, 0x80])
    );
}

#[test]
fn damaged_or_unjoinable_sdk_recordings_never_produce_packets() {
    for recording in [
        [PARAMETERS, &[0, 0, 1, 0x41, 0x80], KEY_AND_DELTA].concat(),
        [PARAMETERS, KEY_AND_DELTA, &[0, 0, 1, 0x65]].concat(),
        [PARAMETERS, KEY_AND_DELTA, &[0, 0, 1, 0x68, 6]].concat(),
        [b"Android SDK error", PARAMETERS, KEY_AND_DELTA].concat(),
        KEY_AND_DELTA.to_vec(),
        [
            &[0, 0, 1, 0x67, 0x42, 0x80, 0x1f, 0xf4][..],
            &[0, 0, 1, 0x68, 5],
            KEY_AND_DELTA,
        ]
        .concat(),
        vec![0; MAX_MESSAGE_BYTES + 1],
    ] {
        assert!(normalize(&recording).is_err());
    }
}
