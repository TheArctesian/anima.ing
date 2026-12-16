//! A time-bound approval for exactly one staged release. Never sent over SSH.
use super::{Connection, Error, OsUpdateAction, send};
use serde_json::Value;
use std::time::Duration;

fn seconds(raw: &str) -> Option<u64> {
    (raw.len() <= 11 && raw.bytes().all(|c| c.is_ascii_digit())).then(|| raw.parse().ok())?
}

pub(super) fn frame(
    action: OsUpdateAction,
    review: Option<&str>,
    (start, end): (Option<&str>, Option<&str>),
    id: Option<&str>,
) -> Result<Option<String>, Error> {
    match (action, start, end, id) {
        (OsUpdateAction::Schedule, Some(from), Some(to), None) => {
            let revision = review.ok_or(Error::Invalid)?;
            let (from, to) = seconds(from).zip(seconds(to)).ok_or(Error::Invalid)?;
            if revision.len() != 64
                || !revision
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                || !(120..=86400).contains(&to.saturating_sub(from))
            {
                return Err(Error::Invalid);
            }
            Ok(Some(format!("schedule {revision} {from} {to}\n")))
        }
        (OsUpdateAction::CancelWindow, None, None, Some(id)) => {
            let key = uuid::Uuid::parse_str(id).map_err(|_| Error::Invalid)?;
            (key.to_string() == id && !key.is_nil())
                .then(|| Some(format!("cancel {key}\n")))
                .ok_or(Error::Invalid)
        }
        (
            OsUpdateAction::Check
            | OsUpdateAction::Download
            | OsUpdateAction::Activate
            | OsUpdateAction::Rollback,
            None,
            None,
            None,
        ) => Ok(None),
        _ => Err(Error::Invalid),
    }
}

pub(super) async fn request(link: &mut Connection, command: &str) -> Result<Value, Error> {
    let Connection::Enrolled(stream) = link else {
        return Err(Error::Unsupported);
    };
    tokio::time::timeout(Duration::from_secs(20), send(stream, command))
        .await
        .map_err(|_| Error::Interrupted)?
}

#[cfg(test)]
mod tests {
    use super::{
        OsUpdateAction::{Activate, CancelWindow, Schedule},
        frame,
    };
    #[test]
    fn windows_never_turn_into_immediate_restarts() {
        let review = "a".repeat(64);
        let from = Some("1900000000");
        let to = Some("1900000120");
        assert_eq!(
            frame(Schedule, Some(&review), (from, to), None).unwrap(),
            Some(format!("schedule {review} 1900000000 1900000120\n"))
        );
        assert!(frame(Activate, Some(&review), (from, to), None).is_err());
        assert!(frame(Schedule, None, (from, to), None).is_err());
        assert!(frame(Schedule, Some(&review), (to, from), None).is_err());
        assert!(frame(CancelWindow, None, (None, None), Some("bad\nstatus")).is_err());
        let id = uuid::Uuid::now_v7().to_string();
        assert_eq!(
            frame(CancelWindow, None, (None, None), Some(&id)).unwrap(),
            Some(format!("cancel {id}\n"))
        );
    }
}
