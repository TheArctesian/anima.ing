//! The word of the kernel that a link, an address or a route changed.
use std::{
    io,
    os::fd::{BorrowedFd, OwnedFd},
};

use rustix::net::{
    AddressFamily, RecvFlags, SocketFlags, SocketType, bind, netlink::SocketAddrNetlink, recv,
    socket_with,
};

use crate::Result;

/// `RTMGRP_LINK`, `RTMGRP_IPV4_IFADDR`, `RTMGRP_IPV4_ROUTE` and `RTMGRP_IPV6_IFADDR`.
const GROUPS: u32 = 0x1 | 0x10 | 0x40 | 0x100;

pub fn open() -> Result<OwnedFd> {
    let flags = SocketFlags::CLOEXEC | SocketFlags::NONBLOCK;
    let events = socket_with(
        AddressFamily::NETLINK,
        SocketType::RAW,
        flags,
        // The number of `NETLINK_ROUTE` is 0, which is also the default.
        None,
    );
    let events = events.map_err(io::Error::from)?;
    bind(&events, &SocketAddrNetlink::new(0, GROUPS)).map_err(io::Error::from)?;
    Ok(events)
}

/// Read what waits. Only that something changed counts, and the next look sees all of it, so a
/// lost or a cut message changes nothing.
pub fn drain(events: BorrowedFd<'_>) {
    let mut message = [0_u8; 8192];
    for _ in 0..1000 {
        match recv(events, &mut message, RecvFlags::empty()) {
            Ok(_) | Err(rustix::io::Errno::NOBUFS) => (),
            Err(_) => return,
        }
    }
}
