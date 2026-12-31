//! A password that a person typed, and the requests that hold one.
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;
use zeroize::{Zeroize as _, Zeroizing};

/// A password of at most `MOST` bytes. It has no `Debug`, so no message can print it by mistake.
#[derive(Deserialize)]
#[serde(try_from = "String")]
pub struct Password<const MOST: usize>(Zeroizing<String>);

impl<const MOST: usize> TryFrom<String> for Password<MOST> {
    type Error = &'static str;

    fn try_from(text: String) -> std::result::Result<Self, Self::Error> {
        let text = Zeroizing::new(text);
        let accepted = text.len() <= MOST && !text.chars().any(char::is_control);
        accepted.then_some(Self(text)).ok_or("invalid password")
    }
}

impl<const MOST: usize> Serialize for Password<MOST> {
    fn serialize<S: Serializer>(&self, to: S) -> std::result::Result<S::Ok, S::Error> {
        to.serialize_str(&self.0)
    }
}

/// A request that can hold a password. All its text is cleared at the end, also after a refusal.
pub struct Wiped(pub Value);

impl Drop for Wiped {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

fn wipe(value: &mut Value) {
    match value {
        Value::String(text) => text.zeroize(),
        Value::Array(values) => values.iter_mut().for_each(wipe),
        Value::Object(members) => members.values_mut().for_each(wipe),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn all_text_of_a_request_is_cleared() {
        let mut args = json!({"source":{"name":"a","password":"b"},"items":[{"path":"c"}],"n":1});
        wipe(&mut args);
        let cleared = json!({"source":{"name":"","password":""},"items":[{"path":""}],"n":1});
        assert_eq!(args, cleared);
    }
}
