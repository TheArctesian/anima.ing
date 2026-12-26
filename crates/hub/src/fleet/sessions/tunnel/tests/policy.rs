//! What the switches of a device permit a session (K4 Section 4, RA-021, RA-033).

use session_relay::{Desktop, Picture, Policy, Transfer};

use super::super::policy::policy_of;
use super::device;
use crate::fleet::devices::Device;

const fn transfer(on: bool) -> Transfer {
    Transfer {
        upload: on,
        download: on,
        copy: on,
        paste: on,
    }
}

fn permitted(desktop: Desktop, edit: impl FnOnce(&mut Device)) -> Policy {
    let mut device = device("desk.lab");
    edit(&mut device);
    policy_of(desktop, &device, false)
}

#[test]
fn ra_021_vnc_has_no_microphone_and_no_drive_whatever_the_rdp_settings_say() {
    let expected = Policy {
        desktop: Desktop::Vnc,
        view_only: false,
        picture: Picture::Drawn,
        transfer: transfer(true),
        microphone: false,
        shared_drive: false,
    };
    assert_eq!(permitted(Desktop::Vnc, |_| {}), expected);
    let rdp = Policy {
        desktop: Desktop::Rdp,
        microphone: true,
        shared_drive: true,
        ..expected
    };
    assert_eq!(permitted(Desktop::Rdp, |_| {}), rdp);
}

#[test]
fn ra_033_each_switch_of_the_device_is_its_own_switch_of_the_session() {
    let all = permitted(Desktop::Rdp, |_| {});
    for (edit, expected) in [
        (
            (|device| device.transfer.upload = false) as fn(&mut Device),
            Transfer {
                upload: false,
                ..all.transfer
            },
        ),
        (
            |device| device.transfer.download = false,
            Transfer {
                download: false,
                ..all.transfer
            },
        ),
        (
            |device| device.transfer.copy = false,
            Transfer {
                copy: false,
                ..all.transfer
            },
        ),
        (
            |device| device.transfer.paste = false,
            Transfer {
                paste: false,
                ..all.transfer
            },
        ),
    ] {
        assert_eq!(permitted(Desktop::Rdp, edit).transfer, expected);
    }
    assert!(!permitted(Desktop::Rdp, |device| device.rdp.microphone = false).microphone);
    assert!(!permitted(Desktop::Rdp, |device| device.rdp.shared_drive = false).shared_drive);
}

#[test]
fn ra_061_a_view_only_session_moves_nothing() {
    for desktop in [Desktop::Rdp, Desktop::Vnc] {
        let expected = Policy {
            desktop,
            view_only: true,
            picture: Picture::Drawn,
            transfer: transfer(false),
            microphone: false,
            shared_drive: false,
        };
        assert_eq!(policy_of(desktop, &device("desk.lab"), true), expected);
    }
}
