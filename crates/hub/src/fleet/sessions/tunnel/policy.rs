//! What the record of a device permits one RDP or VNC session, read when the tunnel opens (K4 Section
//! 4, RA-021, RA-033, GW-015). The relay is the first guard; guacd's own switches in `connect`
//! (`arguments`) are the second.

use session_relay::{Desktop, Picture, Policy, Transfer};

use crate::fleet::devices::{Device, TransferPolicy};

const NOTHING: Transfer = Transfer {
    copy: false,
    paste: false,
    upload: false,
    download: false,
};

pub(super) const fn policy_of(desktop: Desktop, device: &Device, view_only: bool) -> Policy {
    let TransferPolicy {
        upload,
        download,
        copy,
        paste,
    } = device.transfer;
    let rdp = matches!(desktop, Desktop::Rdp);
    Policy {
        desktop,
        view_only,
        picture: Picture::Drawn,
        transfer: if view_only {
            NOTHING
        } else {
            Transfer {
                upload,
                download,
                copy,
                paste,
            }
        },
        microphone: rdp && device.rdp.microphone && !view_only,
        shared_drive: rdp && device.rdp.shared_drive && !view_only,
    }
}
