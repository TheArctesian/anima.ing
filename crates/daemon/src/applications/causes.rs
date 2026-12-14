//! The causes that a hub report may carry, from what the applications owner said.

pub(super) fn container_refusal(cause: &str) -> &'static str {
    match cause {
        "applications_off" => "applications_off",
        "busy" => "busy",
        "no_container" => "no_container",
        "not_adopted" => "not_adopted",
        "migration_held" => "migration_held",
        "protected" => "protected",
        "start_not_permitted" => "start_not_permitted",
        "type_unknown" => "type_unknown",
        "kind_not_permitted" => "kind_not_permitted",
        "secret_unknown" => "secret_unknown",
        _ => "member_unknown",
    }
}

pub(super) fn failure(cause: &str) -> &'static str {
    match cause {
        "busy" => "busy",
        "orphan" => "orphan",
        "limit_seconds" => "limit_seconds",
        "migration_held" => "migration_held",
        _ => "step_failed",
    }
}
