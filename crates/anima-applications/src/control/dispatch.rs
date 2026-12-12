//! Which handler answers a message of the owner socket: a probe, the adopted list, or one type
//! that changes an application.
use std::{
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};

use anima_applications_wire::{Command, Message, Reply};

use crate::{
    Refusal, Work,
    execution::{Fault, hosting},
    request, startup,
};

use super::{
    HostingControl, Pair, adopted, apply, back, failed, public, refused, removal, start_failed,
    wire,
};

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
        let configuration = matches!(message.command, Command::ItemWithConfigurationV1 { .. });
        let public_ask = matches!(message.command, Command::PublicPorts);
        let list = matches!(message.command, Command::Adopted);
        let item = match message.command {
            Command::Probe
            | Command::ProbeApply
            | Command::ProbeConfigurationV1
            | Command::PublicPorts
            | Command::Adopted => None,
            Command::Item { json } | Command::ItemWithConfigurationV1 { json } => {
                match request::read(&json) {
                    Ok(item)
                        if !configuration
                            || matches!(item.work, Work::Apply(_) | Work::Back { .. }) =>
                    {
                        Some(item)
                    }
                    Ok(_) => return refused(Refusal::TypeUnknown),
                    Err(cause) => return refused(cause),
                }
            }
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
        if public_ask {
            let entries = startup::public_ports_now(self.settings).unwrap_or_default();
            return Reply::PublicPorts {
                ports: public::reported(self.ready.paths(), &entries),
            };
        }
        item.map_or_else(
            || self.probe(list, apply_probe),
            |item| {
                let authorized =
                    || self.enabled() && self.authorize(managed.set_on_at, &pair).is_ok();
                let deadline = start + Duration::from_secs(item.seconds);
                if let Some(reply) =
                    self.application((&item, deadline, configuration), stream, &authorized)
                {
                    return reply;
                }
                self.run(&item, start, |deadline| {
                    wire::send(stream, &Reply::Ready).map_err(|_| failed(Fault::CommandFailed))?;
                    wire::await_start(stream, deadline)
                        .map_err(|error| start_failed(error.kind()))?;
                    if !authorized() {
                        return Err(failed(Fault::CommandFailed));
                    }
                    Ok(())
                })
            },
        )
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
