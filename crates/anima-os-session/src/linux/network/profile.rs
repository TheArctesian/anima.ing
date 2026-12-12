//! The `NetworkManager` keyfile of a secured Wi-Fi network, with its password.
//!
//! The console saves the password in the profile, owned by root with mode 0600, as a keyfile that
//! `NetworkManager` loads. `nmcli --ask` gave the password through a secret agent, and the console
//! process has none: `NetworkManager` logged "no secrets: No agents were available" and stopped.

use std::fmt::Write as _;
use zeroize::Zeroizing;

/// The adapter and the exact name of the network that a profile joins.
pub struct Network<'a> {
    pub device: &'a str,
    pub ssid: &'a str,
}

/// How a secured network checks its password, from the `SECURITY` column of `nmcli`.
#[derive(Debug, PartialEq, Eq)]
pub enum KeyManagement {
    /// WPA and WPA2 personal, and the WPA2/WPA3 transition mode.
    WpaPsk,
    /// WPA3 personal only.
    Sae,
}

impl KeyManagement {
    /// `None` for a network that this page cannot join: open, enterprise or WEP.
    pub fn of(security: &str) -> Option<Self> {
        let words: Vec<&str> = security.split_whitespace().collect();
        if words.is_empty()
            || words == ["--"]
            || words.contains(&"802.1X")
            || words.contains(&"WEP")
        {
            return None;
        }
        if words.contains(&"WPA3") && !words.iter().any(|word| *word == "WPA1" || *word == "WPA2") {
            Some(Self::Sae)
        } else {
            Some(Self::WpaPsk)
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::WpaPsk => "wpa-psk",
            Self::Sae => "sae",
        }
    }

    /// WPA personal takes 8 to 63 characters, or 64 hexadecimal digits; WPA3 takes any length.
    pub fn accepts(&self, password: &str) -> bool {
        let length = password.chars().count();
        match self {
            Self::WpaPsk => {
                (8..=63).contains(&length)
                    || (password.len() == 64
                        && password.bytes().all(|byte| byte.is_ascii_hexdigit()))
            }
            Self::Sae => length > 0,
        }
    }
}

/// The text of the keyfile. The SSID is written as its bytes, so that each name is exact.
pub fn keyfile(
    uuid: &str,
    network: &Network,
    key_management: &KeyManagement,
    password: &str,
) -> Zeroizing<String> {
    let Network { device, ssid } = network;
    let bytes = ssid.bytes().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte};");
        text
    });
    Zeroizing::new(format!(
        "[connection]\nid={id}\nuuid={uuid}\ntype=wifi\ninterface-name={device}\n\n\
         [wifi]\nmode=infrastructure\nssid={bytes}\n\n\
         [wifi-security]\nkey-mgmt={key}\npsk={psk}\n\n\
         [ipv4]\nmethod=auto\n\n[ipv6]\nmethod=auto\n",
        id = escaped(ssid).as_str(),
        key = key_management.name(),
        psk = escaped(password).as_str(),
    ))
}

/// A value as a `GLib` key file writes it.
fn escaped(value: &str) -> Zeroizing<String> {
    let mut text = Zeroizing::new(String::with_capacity(value.len()));
    for (index, letter) in value.chars().enumerate() {
        match letter {
            '\\' => text.push_str("\\\\"),
            '\n' => text.push_str("\\n"),
            '\t' => text.push_str("\\t"),
            '\r' => text.push_str("\\r"),
            ' ' if index == 0 => text.push_str("\\s"),
            _ => text.push(letter),
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_management_follows_the_scan() {
        assert_eq!(KeyManagement::of("WPA2"), Some(KeyManagement::WpaPsk));
        assert_eq!(KeyManagement::of("WPA1 WPA2"), Some(KeyManagement::WpaPsk));
        assert_eq!(KeyManagement::of("WPA2 WPA3"), Some(KeyManagement::WpaPsk));
        assert_eq!(KeyManagement::of("WPA3"), Some(KeyManagement::Sae));
        for unsupported in ["", "--", "WPA2 802.1X", "WEP"] {
            assert_eq!(KeyManagement::of(unsupported), None, "{unsupported}");
        }
    }

    #[test]
    fn wpa_personal_refuses_a_password_it_cannot_use() {
        assert!(!KeyManagement::WpaPsk.accepts("short"));
        assert!(KeyManagement::WpaPsk.accepts("eight ch"));
        assert!(KeyManagement::WpaPsk.accepts(&"a".repeat(64)));
        assert!(!KeyManagement::WpaPsk.accepts(&"z".repeat(64)));
        assert!(KeyManagement::Sae.accepts("short"));
    }

    #[test]
    fn the_keyfile_names_the_network_exactly_and_holds_the_password() {
        let text = keyfile(
            "u-1",
            &Network {
                device: "wlp1s0",
                ssid: " Café\\",
            },
            &KeyManagement::Sae,
            "pass word\\x",
        );
        assert!(text.contains("id=\\sCafé\\\\\n"));
        assert!(text.contains("ssid=32;67;97;102;195;169;92;\n"));
        assert!(text.contains("key-mgmt=sae\npsk=pass word\\\\x\n"));
        assert!(text.contains("uuid=u-1\ntype=wifi\ninterface-name=wlp1s0\n"));
    }
}
