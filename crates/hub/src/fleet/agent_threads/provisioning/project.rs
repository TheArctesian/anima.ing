//! Account-scoped project metadata stays on the hub, outside the node command.
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    name: String,
    program: String,
    source: Option<Uuid>,
}

pub(super) fn valid(value: &Value) -> bool {
    let Ok(project) = serde_json::from_value::<Project>(value.clone()) else {
        return false;
    };
    project.name.starts_with(char::is_alphanumeric)
        && project.name.chars().count() <= 80
        && project
            .name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-".contains(c))
        && matches!(project.program.as_str(), "codex" | "claude_code")
        && project.source.is_none_or(|id| !id.is_nil())
}

#[cfg(test)]
mod tests {
    use super::valid;
    use serde_json::json;
    #[test]
    fn labels_are_bounded_and_never_accept_sign_in_data() {
        assert!(valid(&json!({"name":"Clock 2","program":"codex"})));
        for name in ["", "../escape", "a/b", &"a".repeat(81)] {
            assert!(!valid(&json!({"name":name,"program":"codex"})));
        }
        assert!(!valid(
            &json!({"name":"Clock","program":"codex","token":"synthetic"})
        ));
    }
}
