//! Which handler answers a message of the owner socket: a probe, the adopted list, or one type
//! that changes an application.
use std::{os::unix::net::UnixStream, time::Instant};

use anima_applications_wire::Reply;

use crate::{Refusal, Work, execution::hosting, request};

use super::{HostingControl, adopted, apply, back, refused, removal};

#[cfg(target_os = "linux")]
use super::follow;

impl HostingControl<'_> {
    pub(super) fn probe_follow(&self) -> Reply {
        #[cfg(target_os = "linux")]
        if follow::available(self.ready) {
            return Reply::FollowAvailable;
        }
        refused(Refusal::TypeUnknown)
    }

    pub(super) fn follow_log(
        &self,
        (work, deadline): (&Work, Instant),
        stream: &mut UnixStream,
        authorized: &impl Fn() -> bool,
    ) -> Reply {
        #[cfg(target_os = "linux")]
        if let Work::Follow { container, tail } = work {
            return follow::run(self.ready, (container, *tail, deadline), stream, authorized);
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (work, stream, deadline, authorized);
        refused(Refusal::TypeUnknown)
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
        (item, deadline): (&request::Request, Instant),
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
                let reply = apply::run((self.ready, version), stream, deadline, authorized);
                ("application_apply", reply)
            }
            Work::Back { application } => {
                let reply = back::run((self.ready, application), stream, deadline, authorized);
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
