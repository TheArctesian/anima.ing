use std::io::ErrorKind;

use super::super::way::{Ends, HubReason, ends, refused};
use super::bench::CLIENT;
use crate::fleet::{
    devices::Device,
    sessions::{
        AskedPicture, PendingTicket, Protocol,
        tests::fixture::{address, now, operator},
        tunnel::tests::device,
    },
    targets::tests::link_path::COMPUTER,
};

fn ticket(protocol: Protocol) -> PendingTicket {
    PendingTicket {
        operator: operator(),
        session: "0190a000-0000-7000-8009-000000000001".parse().unwrap(),
        client: address(CLIENT),
        device: device(COMPUTER).id,
        protocol,
        display: guac_protocol::Display {
            width: 1280,
            height: 800,
            dpi: 96,
        },
        timezone: None,
        expires_at: now(),
        wake_sent: false,
        view_only: false,
        command: None,
        picture: AskedPicture::Video,
    }
}

fn silent(host: &str) -> Device {
    let mut device = device(host);
    device.rdp.audio_out = false;
    device.rdp.microphone = false;
    device.rdp.shared_drive = false;
    device
}

#[test]
fn drs_008_two_devices_of_the_link_go_direct() {
    let expected = Ends {
        client: CLIENT.parse().unwrap(),
        shown: COMPUTER.parse().unwrap(),
    };
    assert_eq!(
        ends(&ticket(Protocol::Vnc), &device(COMPUTER)),
        Ok(expected),
        "the RDP settings of the device do not matter for VNC"
    );
    assert_eq!(
        ends(&ticket(Protocol::Rdp), &silent(COMPUTER)),
        Ok(expected)
    );
}

#[test]
fn drs_011_the_address_of_each_end_decides_first() {
    let vnc = ticket(Protocol::Vnc);
    for client in ["10.10.0.80", "100.64.0.7", "::1", "::ffff:10.10.0.80"] {
        let from = PendingTicket {
            client: address(client),
            ..vnc.clone()
        };
        assert_eq!(
            ends(&from, &device(COMPUTER)),
            Err(HubReason::ClientNotOnLink),
            "{client}"
        );
    }
    for host in ["10.10.0.21", "desk.home.lan", "fd00::7", ""] {
        assert_eq!(
            ends(&vnc, &device(host)),
            Err(HubReason::DeviceNotOnLink),
            "{host}"
        );
    }
    assert_eq!(ends(&vnc, &device(CLIENT)), Err(HubReason::SameDevice));
}

#[test]
fn k4_15_1_a_session_that_needs_more_than_the_device_has_goes_through_the_hub() {
    let rdp = ticket(Protocol::Rdp);
    for more in [
        |device: &mut Device| device.rdp.audio_out = true,
        |device: &mut Device| device.rdp.microphone = true,
        |device: &mut Device| device.rdp.shared_drive = true,
    ] {
        let mut device = silent(COMPUTER);
        more(&mut device);
        assert_eq!(ends(&rdp, &device), Err(HubReason::Settings));
    }
    let woken = PendingTicket {
        wake_sent: true,
        ..ticket(Protocol::Vnc)
    };
    assert_eq!(ends(&woken, &device(COMPUTER)), Err(HubReason::Settings));
    assert_eq!(
        ends(&ticket(Protocol::Ssh), &device(COMPUTER)),
        Err(HubReason::NotSupported)
    );
}

#[test]
fn od_drs3_a_rule_that_limits_the_session_keeps_it_at_the_hub() {
    let vnc = ticket(Protocol::Vnc);
    let viewing = PendingTicket {
        view_only: true,
        ..vnc.clone()
    };
    assert_eq!(
        ends(&viewing, &device(COMPUTER)),
        Err(HubReason::Restricted)
    );
    for limit in [
        |device: &mut Device| device.transfer.copy = false,
        |device: &mut Device| device.transfer.paste = false,
    ] {
        let mut device = device(COMPUTER);
        limit(&mut device);
        assert_eq!(ends(&vnc, &device), Err(HubReason::Restricted));
    }
}

#[test]
fn k4_15_1_each_refused_dial_has_its_reason() {
    for (dial, reason) in [
        (ErrorKind::PermissionDenied, HubReason::NotSupported),
        (ErrorKind::InvalidData, HubReason::NotSupported),
        (ErrorKind::TimedOut, HubReason::NotAnswered),
        (ErrorKind::NotConnected, HubReason::NotAnswered),
        (ErrorKind::ConnectionRefused, HubReason::NotAnswered),
        (ErrorKind::NotFound, HubReason::NotAnswered),
    ] {
        assert_eq!(refused(dial), reason, "{dial}");
    }
}
