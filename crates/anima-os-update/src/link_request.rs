use std::io::BufRead;

pub(super) struct Request {
    pub(super) action: String,
    pub(super) review: Option<String>,
}

// Only the public remote operations may cross the socket. Never accept worker
// commands, arguments, paths, or an unreviewed restart.
pub(super) fn read(input: impl BufRead) -> Option<Request> {
    let mut line = String::new();
    input.take(80).read_line(&mut line).ok()?;
    let line = line.strip_suffix('\n')?;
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
    })
}

#[cfg(test)]
mod tests {
    use super::read;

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
