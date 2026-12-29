//! The date, only when the kernel holds the clock synchronized.
//!
//! `timedatectl` reads that from the kernel. A clock that a person or a flat battery moved is not
//! synchronized until a time server corrects it.
use std::{
    process::{Command, Stdio},
    time::SystemTime,
};

pub fn synchronized_now() -> Option<u64> {
    let shown = Command::new("timeout")
        .args(["10", "timedatectl", "show", "--property=NTPSynchronized"])
        .stdin(Stdio::null())
        .output();
    now_if(&shown.ok()?.stdout, SystemTime::now())
}

fn now_if(shown: &[u8], now: SystemTime) -> Option<u64> {
    if shown.trim_ascii() != b"NTPSynchronized=yes" {
        return None;
    }
    let now = now.duration_since(SystemTime::UNIX_EPOCH);
    now.ok().map(|now| now.as_secs())
}

#[cfg(test)]
mod tests {
    use super::now_if;
    use std::time::{Duration, SystemTime};

    #[test]
    fn only_a_synchronized_clock_gives_a_date() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(7);
        assert_eq!(now_if(b"NTPSynchronized=yes\n", now), Some(7));
        for shown in ["NTPSynchronized=no\n", ""] {
            assert_eq!(now_if(shown.as_bytes(), now), None);
        }
    }
}
