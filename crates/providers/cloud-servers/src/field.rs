//! What a person types to connect an account, and the checked values.

mod pasted;
mod setup;

use std::collections::BTreeMap;

use zeroize::Zeroizing;

pub use setup::Setup;

use crate::Provider;

/// One field of the form of a provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    /// Never shown again after it is stored.
    pub secret: bool,
    pub required: bool,
    /// Where to get it, in one or two sentences.
    pub help: &'static str,
    /// The page of the provider where it is made.
    pub link: Option<&'static str>,
    /// The only values, for a field that is a choice.
    pub choices: &'static [Choice],
    pub longest: usize,
    /// A whole file, whose value has spaces and lines.
    pub file: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub value: &'static str,
    pub label: &'static str,
}

impl Field {
    /// Whether [`Credentials::pasted`] finds the value in the text that the provider showed.
    #[must_use]
    pub fn is_pasted(&self) -> bool {
        self.choices.is_empty() && !matches!(self.key, "url" | "project")
    }

    pub(crate) const fn secret(key: &'static str, label: &'static str, help: &'static str) -> Self {
        Self {
            key,
            label,
            secret: true,
            required: true,
            help,
            link: None,
            choices: &[],
            longest: 300,
            file: false,
        }
    }

    pub(crate) const fn at(mut self, link: &'static str) -> Self {
        self.link = Some(link);
        self
    }
}

impl Provider {
    /// The shortest ways to the values of the form: one, or one for each region (CVM-036).
    #[must_use]
    pub const fn setups(self) -> &'static [Setup] {
        match self {
            Self::Hetzner => setup::HETZNER,
            Self::DigitalOcean => setup::DIGITALOCEAN,
            Self::Vultr => setup::VULTR,
            Self::Aws => setup::AWS,
            Self::Azure => setup::AZURE,
            Self::Google => setup::GOOGLE,
            Self::Ovhcloud => setup::OVHCLOUD,
            Self::Proxmox => setup::PROXMOX,
        }
    }
}

/// Why a value of the form is refused. Names the field, never the value (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{key}: {rule}")]
pub struct FieldFault {
    pub key: &'static str,
    pub rule: &'static str,
}

/// The values of the fields of one account. No `Debug`: most are secrets.
#[derive(Clone, Default)]
pub struct Credentials(BTreeMap<String, Zeroizing<String>>);

impl Credentials {
    /// The values with the spaces around them removed; an empty value is no value.
    pub fn new(values: impl IntoIterator<Item = (String, Zeroizing<String>)>) -> Self {
        Self(
            values
                .into_iter()
                .filter_map(|(key, value)| {
                    let value = value.trim();
                    (!value.is_empty()).then(|| (key, Zeroizing::new(value.to_owned())))
                })
                .collect(),
        )
    }

    /// The values in the text that a provider showed (CVM-036). The text is not kept.
    #[must_use]
    pub fn pasted(provider: Provider, text: &str) -> Self {
        pasted::read(provider, text)
    }

    /// These values, and those of `other` for the keys that are not here.
    #[must_use]
    pub fn or(mut self, other: Self) -> Self {
        for (key, value) in other.0 {
            self.0.entry(key).or_insert(value);
        }
        self
    }

    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(|value| value.as_str())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    pub(crate) fn set(&mut self, key: &str, value: String) {
        self.0.insert(key.to_owned(), Zeroizing::new(value));
    }

    /// # Errors
    /// The first field that is missing, too long, not visible ASCII text, not one of its choices
    /// or not of the form.
    pub(crate) fn check(&self, fields: &'static [Field]) -> Result<(), FieldFault> {
        for field in fields {
            let fault = |rule| FieldFault {
                key: field.key,
                rule,
            };
            let Some(value) = self.get(field.key) else {
                if field.required {
                    return Err(fault("must have a value"));
                }
                continue;
            };
            if value.len() > field.longest {
                return Err(fault("is too long"));
            }
            let fits =
                |byte: u8| byte.is_ascii_graphic() || (field.file && byte.is_ascii_whitespace());
            if !value.bytes().all(fits) {
                return Err(fault("must be one word of letters, digits and signs"));
            }
            if !field.choices.is_empty() && !field.choices.iter().any(|one| one.value == value) {
                return Err(fault("must be one of the choices"));
            }
        }
        Ok(())
    }
}
