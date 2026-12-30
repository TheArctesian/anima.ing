//! An old server that shares its folders with SMB 3. Older versions are refused, because a machine
//! in between could read and change what they send.
pub mod mount;
pub mod negotiate;
pub mod shares;

use std::net::SocketAddr;

use crate::request::Password;

/// Who signs in, and where. The address was checked and does not change any more.
#[derive(Clone, Copy, Debug)]
pub struct Login<'a> {
    pub address: SocketAddr,
    pub name: Option<&'a str>,
    pub password: Option<&'a Password>,
}

impl<'a> Login<'a> {
    /// The domain and the name of the account. Without a name the sign-in is anonymous.
    fn account(&self) -> (Option<&'a str>, &'a str) {
        let name = self.name.unwrap_or_default();
        match name.split_once('\\') {
            Some((domain, name)) => (Some(domain), name),
            None => (None, name),
        }
    }

    fn password(&self) -> &'a str {
        self.password.map_or_default(Password::expose)
    }

    /// The address in the form that the kernel and Samba read.
    fn ip(&self) -> String {
        match self.address {
            SocketAddr::V6(six) if six.scope_id() != 0 => {
                format!("{}%{}", six.ip(), six.scope_id())
            }
            other => other.ip().to_string(),
        }
    }

    /// The name of the server inside a share path, where an IPv6 address has a form of its own.
    fn host(&self) -> String {
        match self.address {
            SocketAddr::V4(four) => four.ip().to_string(),
            SocketAddr::V6(six) => {
                format!(
                    "{}.ipv6-literal.net",
                    six.ip().to_string().replace(':', "-")
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login(address: &str, name: Option<&'static str>) -> Login<'static> {
        Login {
            address: address.parse().unwrap(),
            name,
            password: None,
        }
    }

    #[test]
    fn the_forms_of_an_address_and_an_account() {
        let six = login("[fe80::1%3]:445", Some("HOME\\ann"));
        assert_eq!(six.ip(), "fe80::1%3");
        assert_eq!(six.host(), "fe80--1.ipv6-literal.net");
        assert_eq!(six.account(), (Some("HOME"), "ann"));
        let four = login("10.0.0.2:445", None);
        assert_eq!(
            (four.ip(), four.host()),
            ("10.0.0.2".into(), "10.0.0.2".into())
        );
        assert_eq!((four.account(), four.password()), ((None, ""), ""));
    }
}
