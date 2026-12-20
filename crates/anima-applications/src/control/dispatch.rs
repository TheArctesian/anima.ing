//! Which handler answers a message of the owner socket: a probe, the adopted list, or one type
//! that changes an application.
use std::{
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};

use anima_applications_wire::{Command, Message, Reply};

use crate::{
    Refusal, Settings, Work,
    execution::{Fault, hosting},
    request,
    startup::{self, Ready},
};

use super::{
    HostingControl, Pair, adopted, apply, back, failed, public, refused, removal, start_failed,
    wire,
};

#[cfg(target_os = "linux")]
use super::follow;

/// The answer for the claim member `graphicsProcessors` (K10 Section 4, version 0.12): the
/// setting as the program read it at its start; a message is answered only while the file still
/// says the same (`enabled`).
fn graphics_processors(settings: &Settings) -> Reply {
    Reply::GraphicsProcessors {
        on: settings.graphics_processors,
    }
}

pub(super) fn probe_follow(ready: &Ready) -> Reply {
    #[cfg(target_os = "linux")]
    if follow::available(ready) {
        return Reply::FollowAvailable;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = ready;
    refused(Refusal::TypeUnknown)
}

pub(super) fn follow_log(
    (ready, work, deadline): (&Ready, &Work, Instant),
    stream: &mut UnixStream,
    authorized: &impl Fn() -> bool,
) -> Reply {
    #[cfg(target_os = "linux")]
    if let Work::Follow { container, tail } = work {
        return follow::run(ready, (container, *tail, deadline), stream, authorized);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (ready, work, stream, deadline, authorized);
    refused(Refusal::TypeUnknown)
}

#[derive(Clone, Copy)]
enum Destination {
    Ordinary,
    Configuration,
    Follow,
}

fn read_item(command: Command) -> Result<Option<(request::Request, Destination)>, Refusal> {
    let (json, destination) = match command {
        Command::Item { json } => (json, Destination::Ordinary),
        Command::ItemWithConfigurationV1 { json } => (json, Destination::Configuration),
        Command::Follow { json } => (json, Destination::Follow),
        _ => return Ok(None),
    };
    let item = request::read(&json)?;
    let supported = match destination {
        Destination::Ordinary => !matches!(item.work, Work::Follow { .. }),
        Destination::Configuration => matches!(item.work, Work::Apply(_) | Work::Back { .. }),
        Destination::Follow => matches!(item.work, Work::Follow { .. }),
    };
    if !supported {
        return Err(Refusal::TypeUnknown);
    }
    Ok(Some((item, destination)))
}

impl HostingControl<'_> {
    pub(super) fn handle(&self, stream: &mut UnixStream, message: Message) -> Reply {
        let start = Instant::now();
        if !self.enabled() {
            return refused(Refusal::ApplicationsOff);
        }
        let Some(pair) = Pair::of(&message.origin, &message.device) else {
            return refused(Refusal::MemberUnknown);
        };
        let apply_probe = matches!(message.command, Command::ProbeApply);
        let configuration_probe = matches!(message.command, Command::ProbeConfigurationV1);
        let cancel_probe = matches!(message.command, Command::ProbeCancelV1);
        let follow_probe = matches!(message.command, Command::ProbeFollow);
        let public_ask = matches!(message.command, Command::PublicPorts);
        let graphics_ask = matches!(message.command, Command::GraphicsProcessors);
        let list = matches!(message.command, Command::Adopted);
        let item = match read_item(message.command) {
            Ok(item) => item,
            Err(cause) => return refused(cause),
        };
        let Some(managed) = self.ready.settings().managed.as_ref() else {
            return refused(Refusal::ApplicationsOff);
        };
        if let Err(cause) = self.authorize(managed.set_on_at, &pair) {
            return refused(cause);
        }
        if configuration_probe {
            return Reply::ConfigurationV1Available;
        }
        if cancel_probe {
            return Reply::CancelV1Available;
        }
        if follow_probe {
            return probe_follow(self.ready);
        }
        if public_ask {
            return self.public_ports();
        }
        if graphics_ask {
            return graphics_processors(self.ready.settings());
        }
        item.map_or_else(
            || self.probe(list, apply_probe),
            |(item, destination)| {
                let authorized =
                    || self.enabled() && self.authorize(managed.set_on_at, &pair).is_ok();
                self.run_item((&item, destination, start), stream, &authorized)
            },
        )
    }

    fn public_ports(&self) -> Reply {
        let entries = startup::public_ports_now(self.settings).unwrap_or_default();
        Reply::PublicPorts {
            ports: public::reported(self.ready.paths(), &entries),
        }
    }

    fn run_item(
        &self,
        (item, destination, start): (&request::Request, Destination, Instant),
        stream: &mut UnixStream,
        authorized: &impl Fn() -> bool,
    ) -> Reply {
        let deadline = start + Duration::from_secs(item.seconds);
        if matches!(destination, Destination::Follow) {
            return follow_log((self.ready, &item.work, deadline), stream, authorized);
        }
        let configuration = matches!(destination, Destination::Configuration);
        if let Some(reply) = self.application((item, deadline, configuration), stream, authorized) {
            return reply;
        }
        self.run(item, start, |deadline| {
            wire::send(stream, &Reply::Ready).map_err(|_| failed(Fault::CommandFailed))?;
            wire::await_start(stream, deadline).map_err(|error| start_failed(error.kind()))?;
            if !authorized() {
                return Err(failed(Fault::CommandFailed));
            }
            Ok(())
        })
    }

    /// The answer to a probe or to the request for the adopted list: the list, paired, or whether
    /// an apply can start now.
    pub(super) fn probe(&self, list: bool, apply: bool) -> Reply {
        if list {
            adopted::list(self.ready.settings())
        } else if !apply {
            Reply::Paired
        } else if hosting::available(self.ready.paths()) {
            Reply::ApplyAvailable
        } else {
            refused(Refusal::Busy)
        }
    }

    /// The types that change one application that Anima installed, each on its own socket.
    pub(super) fn application(
        &self,
        (item, deadline, configuration): (&request::Request, Instant, bool),
        stream: &mut UnixStream,
        authorized: &impl Fn() -> bool,
    ) -> Option<Reply> {
        if let Some(work) = adopted::Adopted::of(&item.work) {
            let reply = adopted::run((self.ready, &work), stream, deadline, authorized);
            eprintln!("adopted_apply item={} result={reply:?}", item.id);
            return Some(reply);
        }
        let (name, reply) = match &item.work {
            Work::Apply(version) => {
                eprintln!(
                    "application_apply item={} application={} received",
                    item.id, version.application
                );
                let reply = apply::run(
                    (self.ready, version),
                    stream,
                    (deadline, configuration),
                    authorized,
                );
                ("application_apply", reply)
            }
            Work::Back { application } => {
                let reply = back::run(
                    (self.ready, application),
                    stream,
                    (deadline, configuration),
                    authorized,
                );
                ("application_back", reply)
            }
            Work::Remove(removal) => {
                let reply = removal::run((self.ready, removal), stream, deadline, authorized);
                ("application_remove", reply)
            }
            _ => return None,
        };
        eprintln!("{name} item={} result={reply:?}", item.id);
        Some(reply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(work_type: &str, parameters: &serde_json::Value) -> String {
        serde_json::json!({
            "id": "019acb59-4070-7924-b258-9cc9c7c364f0",
            "type": work_type, "kind": "host", "attempt": 1,
            "lease": {"until": "2026-12-12T07:30:00Z"},
            "limits": {"seconds":15,"idleSeconds":0,"memoryBytes":0,"diskBytes":0,"orphanSeconds":0},
            "project": null, "secrets": [], "parameters": parameters
        })
        .to_string()
    }

    #[test]
    fn each_private_socket_command_refuses_the_other_work_type() {
        let follow = item(
            "container_follow",
            &serde_json::json!({"container": "a".repeat(64), "tail": 0}),
        );
        let back = item(
            "application_back",
            &serde_json::json!({"application":"019acb59-4070-7924-b258-9cc9c7c364f0"}),
        );
        assert!(matches!(
            read_item(Command::Follow {
                json: follow.clone()
            }),
            Ok(Some((_, Destination::Follow)))
        ));
        assert!(matches!(
            read_item(Command::ItemWithConfigurationV1 { json: back.clone() }),
            Ok(Some((_, Destination::Configuration)))
        ));
        for blocked in [
            Command::Item {
                json: follow.clone(),
            },
            Command::ItemWithConfigurationV1 { json: follow },
            Command::Follow { json: back },
        ] {
            assert!(matches!(read_item(blocked), Err(Refusal::TypeUnknown)));
        }
    }

    #[test]
    fn k10_4_the_answer_for_the_claim_is_the_setting_that_the_program_read() {
        let answer = |on| {
            let settings = Settings {
                graphics_processors: on,
                ..Settings::after_install()
            };
            serde_json::to_value(graphics_processors(&settings)).expect("a reply")
        };
        let expected = |on| serde_json::json!({"outcome": "graphics_processors", "on": on});
        assert_eq!(answer(true), expected(true));
        assert_eq!(answer(false), expected(false));
    }
}
