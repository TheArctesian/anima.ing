//! The keyring account identifies one consent, never a reusable port alone.
use super::Failure;
use hyper::header::HeaderValue;
use keyring::Entry;
use uuid::Uuid;
use zeroize::Zeroizing;

fn entry(port: u16, id: Uuid) -> Result<Entry, Failure> {
    Entry::new("ing.anima.local-model", &format!("127.0.0.1:{port}/{id}"))
        .map_err(|_| Failure::Keyring)
}

fn validate(key: &str) -> Result<(), Failure> {
    if key.is_empty() || key.len() > 4096 || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(Failure::InvalidKey);
    }
    Ok(())
}

pub(super) fn save(port: u16, key: &str) -> Result<Uuid, Failure> {
    validate(key)?;
    let id = Uuid::new_v4();
    entry(port, id)?
        .set_password(key)
        .map_err(|_| Failure::Keyring)?;
    Ok(id)
}

pub(super) fn remove(port: u16, id: Uuid) -> Result<(), Failure> {
    match entry(port, id)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(Failure::Keyring),
    }
}

pub(super) fn load(port: u16, id: Uuid) -> Result<HeaderValue, Failure> {
    header(entry(port, id)?.get_password())
}

fn header(value: keyring::Result<String>) -> Result<HeaderValue, Failure> {
    let key = Zeroizing::new(value.map_err(|_| Failure::Keyring)?);
    validate(&key)?;
    let bearer = Zeroizing::new(format!("Bearer {}", key.as_str()));
    let mut header = HeaderValue::from_bytes(bearer.as_bytes()).map_err(|_| Failure::InvalidKey)?;
    header.set_sensitive(true);
    Ok(header)
}

#[test]
fn local_agent_credentials_are_sensitive_and_never_fall_back() {
    let value = header(Ok("demo-key".into())).unwrap();
    assert_eq!(value, "Bearer demo-key");
    assert!(!format!("{value:?}").contains("demo-key"));
    for invalid in ["", "demo key", "demo\r\nX: value", &"a".repeat(4097)] {
        assert!(header(Ok(invalid.into())).is_err());
    }
    assert!(header(Err(keyring::Error::NoEntry)).is_err());
    let locked = keyring::Error::NoStorageAccess(Box::new(std::io::Error::other("demo-key")));
    assert!(
        !header(Err(locked))
            .unwrap_err()
            .to_string()
            .contains("demo-key")
    );
}
