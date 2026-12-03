use super::SettingsError;
use serde_json::Value;

pub(super) fn parse(text: &str) -> Result<Value, SettingsError> {
    let value: Value = serde_json::from_str(text).map_err(|_| SettingsError::Invalid)?;
    let object = value.as_object().ok_or(SettingsError::Invalid)?;
    if object.get("version").and_then(Value::as_u64) != Some(1)
        || object
            .keys()
            .any(|key| !["version", "appearance", "code", "hubs"].contains(&key.as_str()))
    {
        return Err(SettingsError::Invalid);
    }
    for name in ["appearance", "code", "hubs"] {
        if object.get(name).is_some_and(|section| !section.is_object()) {
            return Err(SettingsError::Invalid);
        }
    }
    Ok(value)
}
