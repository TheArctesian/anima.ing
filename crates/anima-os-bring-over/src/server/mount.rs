//! One share, opened by the kernel for reading only.
//!
//! The mount never gets a place in the file tree: it exists only as an open directory of this
//! program and goes away with it, also after a crash. The kernel gets the password in a system
//! call, so that no other program and no file holds it.
use std::{ffi::CString, os::fd::OwnedFd};

use rustix::{
    io::Errno,
    mount::{
        FsMountFlags, FsOpenFlags, MountAttrFlags, fsconfig_create, fsconfig_set_flag,
        fsconfig_set_string, fsmount, fsopen,
    },
};
use zeroize::Zeroizing;

use super::{Login, negotiate};
use crate::{Error, Result};

/// Nothing at the source can be changed, act as a program or a device, or lead elsewhere.
pub(crate) const CLOSED: MountAttrFlags = MountAttrFlags::MOUNT_ATTR_RDONLY
    .union(MountAttrFlags::MOUNT_ATTR_NOSUID)
    .union(MountAttrFlags::MOUNT_ATTR_NODEV)
    .union(MountAttrFlags::MOUNT_ATTR_NOEXEC)
    .union(MountAttrFlags::MOUNT_ATTR_NOSYMFOLLOW);

const OPTIONS: [(&str, &str); 5] = [
    // 3.0 or later. The kernel and the server choose the highest that both know.
    ("vers", "3"),
    ("iocharset", "utf8"),
    // Each look at a file asks the server, so that a change during the copy is seen.
    ("actimeo", "0"),
    // Notice a server that went away within half a minute.
    ("echo_interval", "10"),
    ("sec", "ntlmssp"),
];
/// `soft`: an error, and no endless wait, when the server is gone. `noperm`: the server decides who
/// may read. `nodfs`: a server cannot send us on to another one. `nolease`: with a lease the kernel
/// answers from its memory, and does not see a change that a program at the server itself makes.
const FLAGS: [&str; 5] = ["ro", "soft", "noperm", "nodfs", "nolease"];

/// # Errors
/// The server is away or too old, refuses the sign-in, or has no such share.
pub fn open(login: Login<'_>, share: &str) -> Result<OwnedFd> {
    if share.contains('\\') {
        return Err(Error::BadPath("This path cannot be used."));
    }
    negotiate::require_version_3(login.address)?;
    let context = fsopen("cifs", FsOpenFlags::FSOPEN_CLOEXEC)
        .map_err(|_| Error::Failed("This server cannot open shares."))?;
    configure(&context, login, share)
        .and_then(|()| fsconfig_create(&context))
        .and_then(|()| fsmount(&context, FsMountFlags::FSMOUNT_CLOEXEC, CLOSED))
        .map_err(refusal)
}

fn configure(context: &OwnedFd, login: Login<'_>, share: &str) -> rustix::io::Result<()> {
    let (domain, name) = login.account();
    let password = login.password();
    // With the room for all of it from the start, no copy of the password is left behind.
    let mut secret = Zeroizing::new(Vec::with_capacity(password.len() + 1));
    secret.extend_from_slice(password.as_bytes());
    secret.push(0);
    let secret = std::ffi::CStr::from_bytes_with_nul(&secret).map_err(|_| Errno::INVAL)?;

    let set = |key: &str, value: &str| {
        let value = CString::new(value).map_err(|_| Errno::INVAL)?;
        fsconfig_set_string(context, key, value.as_c_str())
    };
    set("source", &format!("//{}/{share}", login.host()))?;
    set("ip", &login.ip())?;
    for (key, value) in OPTIONS {
        set(key, value)?;
    }
    for flag in FLAGS {
        fsconfig_set_flag(context, flag)?;
    }
    if let Some(domain) = domain.filter(|domain| !domain.is_empty()) {
        set("domain", domain)?;
    }
    // An empty name asks for an anonymous sign-in.
    set("username", name)?;
    fsconfig_set_string(context, "password", secret)
}

fn refusal(errno: Errno) -> Error {
    match errno {
        Errno::ACCESS
        | Errno::PERM
        | Errno::KEYEXPIRED
        | Errno::KEYREVOKED
        | Errno::KEYREJECTED => Error::SignInRefused,
        Errno::NOENT | Errno::NXIO => Error::NotFound("The server has no such share."),
        Errno::OPNOTSUPP => Error::OldProtocol,
        Errno::INVAL | Errno::NOMEM | Errno::NODEV => {
            Error::Failed("This server cannot open the share.")
        }
        _ => Error::NoAnswer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_is_closed_and_each_refusal_has_its_reason() {
        for flag in [
            MountAttrFlags::MOUNT_ATTR_RDONLY,
            MountAttrFlags::MOUNT_ATTR_NOSUID,
            MountAttrFlags::MOUNT_ATTR_NODEV,
            MountAttrFlags::MOUNT_ATTR_NOEXEC,
            MountAttrFlags::MOUNT_ATTR_NOSYMFOLLOW,
        ] {
            assert!(CLOSED.contains(flag));
        }
        assert!(OPTIONS.contains(&("vers", "3")));
        for flag in ["ro", "nodfs", "nolease"] {
            assert!(FLAGS.contains(&flag), "{flag}");
        }
        assert_eq!(refusal(Errno::ACCESS), Error::SignInRefused);
        assert_eq!(refusal(Errno::NOENT).code(), "not_found");
        assert_eq!(refusal(Errno::HOSTDOWN), Error::NoAnswer);
        assert_eq!(refusal(Errno::OPNOTSUPP), Error::OldProtocol);
    }
}
