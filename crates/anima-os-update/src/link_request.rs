use std::io::BufRead;

pub(super) struct Request {
    pub(super) action: String,
    pub(super) review: Option<String>,
    pub(super) window: Option<Vec<String>>,
    /// The owner's switch of unattended activation (`unattended on|off`, R-905).
    pub(super) unattended: Option<bool>,
}

// Only the public remote operations may cross the socket. Never accept worker
// commands, arguments, paths, or an unreviewed restart.
pub(super) fn read(input: impl BufRead) -> Option<Request> {
    let mut line = String::new();
    input.take(112).read_line(&mut line).ok()?;
    let line = line.strip_suffix('\n')?;
    if let Some(args) = window(line) {
        return Some(Request {
            action: "window".into(),
            review: None,
            window: Some(args),
            unattended: None,
        });
    }
    let switch = match line {
        "unattended on" => Some(true),
        "unattended off" => Some(false),
        _ => None,
    };
    if let Some(enabled) = switch {
        return Some(Request {
            action: "unattended".into(),
            review: None,
            window: None,
            unattended: Some(enabled),
        });
    }
    let (action, review) = match line.split_once(' ') {
        None if matches!(line, "status" | "check" | "download") => (line, None),
        Some((action @ ("activate" | "rollback"), revision))
            if revision.len() == 64
                && revision
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) =>
        {
            (action, Some(revision.to_owned()))
        }
        _ => return None,
    };
    Some(Request {
        action: action.to_owned(),
        review,
        window: None,
        unattended: None,
    })
}

fn window(line: &str) -> Option<Vec<String>> {
    let number = |s: &str| (1..=11).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    match line.split(' ').collect::<Vec<_>>().as_slice() {
        ["schedule", review, start, end]
            if review.len() == 64
                && review
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                && number(start)
                && number(end) =>
        {
            Some(vec![
                "schedule-activation".into(),
                (*review).into(),
                (*start).into(),
                (*end).into(),
            ])
        }
        ["cancel", id]
            if id.len() == 36
                && id.bytes().enumerate().all(|(index, b)| {
                    if matches!(index, 8 | 13 | 18 | 23) {
                        b == b'-'
                    } else {
                        b.is_ascii_hexdigit() && !b.is_ascii_uppercase()
                    }
                }) =>
        {
            Some(vec!["cancel-activation".into(), (*id).into()])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn approved_window_frames_only() {
        let review = "ab".repeat(32);
        let frame = format!("schedule {review} 1900000000 1900000120\n");
        let request = read(frame.as_bytes()).unwrap();
        assert_eq!(
            request.window.unwrap(),
            ["schedule-activation", &review, "1900000000", "1900000120"]
        );
        assert!(
            read(b"cancel aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee\n".as_slice())
                .unwrap()
                .window
                .is_some()
        );
        for bad in [
            "attempt-window\n",
            "cancel all\n",
            "schedule no 1 2\n",
            &format!("schedule {review} 0 -1\n"),
        ] {
            assert!(read(bad.as_bytes()).is_none());
        }
    }

    /// R-905: the owner's switch is exactly `unattended on` or `unattended off`; an attempt,
    /// which may restart the device, never crosses the socket.
    #[test]
    fn r_905_only_the_fixed_switch_of_unattended_activation() {
        for (line, enabled) in [("unattended on\n", true), ("unattended off\n", false)] {
            let request = read(line.as_bytes()).unwrap();
            assert_eq!(request.unattended, Some(enabled));
            assert!(request.window.is_none() && request.review.is_none());
        }
        for line in [
            "unattended\n",
            "unattended on",
            "unattended maybe\n",
            "unattended on now\n",
            "unattended  on\n",
            "Unattended on\n",
        ] {
            assert!(read(line.as_bytes()).is_none(), "{line:?}");
        }
    }

    #[test]
    fn only_reviewed_restarts_and_fixed_actions() {
        for action in ["status", "check", "download"] {
            assert!(
                read(format!("{action}\n").as_bytes())
                    .is_some_and(|r| r.action == action && r.review.is_none())
            );
        }
        let revision = "a0".repeat(32);
        for action in ["activate", "rollback"] {
            assert!(
                read(format!("{action} {revision}\n").as_bytes())
                    .is_some_and(|r| r.review.as_ref() == Some(&revision))
            );
        }
        for line in [
            "activate\n",
            "rollback\n",
            "check-run\n",
            "download --force\n",
            "status",
            "activate bad\n",
            &format!("activate {revision}x\n"),
            &format!("rollback {}\n", revision.to_uppercase()),
            &format!("activate-run {revision}\n"),
        ] {
            assert!(read(line.as_bytes()).is_none());
        }
    }
}
