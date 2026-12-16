//! Names shared by the phone launch gate and the local directory owner.
//! A name alone is never a grant. Callers check the exact live parent offer
//! and the daemon additionally checks its enrollment and each directory identity.

pub const DEPTH: usize = 8;

#[must_use]
pub fn workspace_name(name: &str) -> bool {
    name == "Anima-Workspaces"
        || name
            .strip_prefix("Anima-Workspaces-")
            .is_some_and(|uid| !uid.is_empty() && uid.bytes().all(|byte| byte.is_ascii_digit()))
}

#[must_use]
pub fn component(name: &str) -> bool {
    name.starts_with(char::is_alphanumeric)
        && name.chars().count() <= 80
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-".contains(c))
}

#[must_use]
pub fn parent(path: &str) -> Option<&str> {
    if !path.starts_with('/') {
        return None;
    }
    let (parent, name) = path.rsplit_once('/')?;
    if !component(name) {
        return None;
    }
    for part in parent.rsplit('/').take(DEPTH) {
        if workspace_name(part) {
            return Some(parent);
        }
        if !component(part) {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_parent_is_exact_and_bounded() {
        for root in ["/a/Anima-Workspaces", "/a/Anima-Workspaces-501"] {
            let base = format!("{root}/Studio/Übung");
            assert_eq!(parent(&format!("{base}/Clock")), Some(base.as_str()));
            assert!(parent(&format!("{root}{}", "/x".repeat(DEPTH + 1))).is_none());
        }
        for invalid in [
            "/Anima-Workspaces-/x",
            "/Anima-Workspaces-abc/x",
            "/Anima-Workspaces//x",
            "/Anima-Workspaces/a/../x",
            "/other/Clock",
            "Anima-Workspaces/Clock",
        ] {
            assert!(parent(invalid).is_none());
        }
    }
}
