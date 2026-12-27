mod client;
mod control;
mod gateway;
mod held;
mod policy;
mod quality;
mod size;
mod ticket;
mod withheld;

use guac_protocol::{Decoder, Instruction};

use crate::relay::Relay;
use crate::{Desktop, Picture, Policy, Transfer};

/// Every switch that the protocol has is on.
const fn policy_for(desktop: Desktop) -> Policy {
    let rdp = matches!(desktop, Desktop::Rdp);
    Policy {
        desktop,
        view_only: false,
        picture: Picture::Drawn,
        transfer: Transfer {
            upload: true,
            download: true,
            copy: true,
            paste: true,
        },
        microphone: rdp,
        shared_drive: rdp,
    }
}

fn decoded(wire: &str) -> Instruction {
    let mut instructions = Decoder::new().feed(wire.as_bytes()).unwrap();
    assert_eq!(instructions.len(), 1, "one instruction in {wire:?}");
    instructions.remove(0)
}

fn relay_for(desktop: Desktop, edit: impl FnOnce(&mut Policy)) -> Relay {
    let mut policy = policy_for(desktop);
    edit(&mut policy);
    Relay::new(policy)
}

fn rdp(edit: impl FnOnce(&mut Policy)) -> Relay {
    relay_for(Desktop::Rdp, edit)
}

/// The defaults of a device record: no microphone and no shared drive.
fn relay() -> Relay {
    relay_for(Desktop::Rdp, |policy| {
        policy.microphone = false;
        policy.shared_drive = false;
    })
}

fn prompted(names: &[&str]) -> Relay {
    let mut relay = relay();
    relay.on_gateway(Instruction::new("required", names.iter().copied()));
    relay
}
