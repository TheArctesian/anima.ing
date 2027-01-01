//! A request of a program for a cloud model. Pure. Only the name of the model changes: each other
//! member goes to the provider byte for byte (MGW-007, MGW-021).

use std::{collections::BTreeMap, fmt};

use serde::{
    Deserialize, Deserializer,
    de::{self, MapAccess, Visitor},
};
use serde_json::value::{RawValue, to_raw_value};

/// The forms of API have some tens of members. Each one costs memory beside its text.
const MOST_MEMBERS: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(super) enum Invalid {
    #[error("the body is not a JSON object with a model")]
    Body,
    /// It would reach a model that the operator does not offer, or work that nobody can stop.
    #[error("the body asks for other models or for work in the background")]
    Member,
}

type Raw = BTreeMap<String, Box<RawValue>>;

struct Members(Raw);

impl<'de> Deserialize<'de> for Members {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Reader)
    }
}

/// Stops at the first member past the limit, before the rest takes memory.
struct Reader;

impl<'de> Visitor<'de> for Reader {
    type Value = Members;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Members, A::Error> {
        let mut members = Raw::new();
        while let Some(name) = map.next_key()? {
            members.insert(name, map.next_value()?);
            if members.len() > MOST_MEMBERS {
                return Err(de::Error::custom("too many members"));
            }
        }
        Ok(Members(members))
    }
}

/// What the program sent. It has no `Debug`, because it holds the prompt (LOG-007).
pub(super) struct Asked {
    /// The name that the operator gave to the upstream.
    pub upstream: String,
    /// The name of the model at the provider, which can hold a slash.
    pub model: String,
    members: Raw,
}

impl Asked {
    /// # Errors
    /// [`Invalid`] for a body with no `<upstream>/<model>`, or with a member that the gateway refuses.
    pub fn read(body: &[u8]) -> Result<Self, Invalid> {
        let Members(members) = serde_json::from_slice(body).map_err(|_| Invalid::Body)?;
        let asks = |name: &str| {
            let value = members.get(name).map(|value| value.get());
            value.is_some_and(|value| !matches!(value, "null" | "false"))
        };
        if asks("models") || asks("background") {
            return Err(Invalid::Member);
        }
        let name: String = members
            .get("model")
            .and_then(|model| serde_json::from_str(model.get()).ok())
            .ok_or(Invalid::Body)?;
        let (upstream, model) = name.split_once('/').ok_or(Invalid::Body)?;
        Ok(Self {
            upstream: upstream.to_owned(),
            model: model.to_owned(),
            members,
        })
    }

    /// The body for the provider.
    ///
    /// # Errors
    /// [`Invalid`], which a body that [`Asked::read`] took cannot give.
    pub fn for_provider(mut self) -> Result<Vec<u8>, Invalid> {
        let model = to_raw_value(&self.model).map_err(|_| Invalid::Body)?;
        self.members.insert("model".to_owned(), model);
        serde_json::to_vec(&self.members).map_err(|_| Invalid::Body)
    }
}

#[cfg(test)]
mod tests {
    use super::{Asked, Invalid, MOST_MEMBERS};

    #[test]
    fn mgw_007_only_the_name_of_the_model_changes() {
        let body = br#"{"model":"deep/org/Big","seed":12345678901234567890123,"x":[1.10, "a"]}"#;
        let asked = Asked::read(body).unwrap();
        assert_eq!(
            (asked.upstream.as_str(), asked.model.as_str()),
            ("deep", "org/Big")
        );
        let sent = String::from_utf8(asked.for_provider().unwrap()).unwrap();
        assert_eq!(
            sent,
            r#"{"model":"org/Big","seed":12345678901234567890123,"x":[1.10, "a"]}"#
        );
    }

    #[test]
    fn a_second_name_cannot_pass_beside_the_checked_one() {
        let asked = Asked::read(br#"{"model":"a/one","model":"b/two"}"#).unwrap();
        assert_eq!(asked.upstream, "b");
        assert_eq!(asked.for_provider().unwrap(), br#"{"model":"two"}"#);
    }

    #[test]
    fn mgw_007_no_member_reaches_past_the_offered_model_or_the_stop() {
        for member in [r#""models":["not/offered"]"#, r#""background":true"#] {
            let body = format!(r#"{{"model":"a/b",{member}}}"#);
            assert_eq!(Asked::read(body.as_bytes()).err(), Some(Invalid::Member));
        }
        let harmless = br#"{"model":"a/b","background":false,"models":null}"#;
        assert!(Asked::read(harmless).is_ok());
    }

    #[test]
    fn a_body_of_very_many_members_is_invalid() {
        let members = |count: usize| {
            let more: Vec<_> = (1..count).map(|n| format!(r#""m{n}":1"#)).collect();
            format!(r#"{{"model":"a/b",{}}}"#, more.join(","))
        };
        assert!(Asked::read(members(MOST_MEMBERS).as_bytes()).is_ok());
        assert!(Asked::read(members(MOST_MEMBERS + 1).as_bytes()).is_err());
    }

    #[test]
    fn a_body_with_no_cloud_model_is_invalid() {
        for body in ["", "[]", "{}", r#"{"model":1}"#, r#"{"model":"local"}"#] {
            assert!(Asked::read(body.as_bytes()).is_err(), "{body}");
        }
    }
}
