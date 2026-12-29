use super::*;
use crate::mcp::tools::catalogue;

const UPDATE: &str = "anima_check_update";
const DELETE: &str = "anima_check_delete";

fn state(permissions: &Permissions, name: &str) -> State {
    let catalogue = catalogue();
    let tool = catalogue.iter().find(|entry| entry.name == name);
    permissions.state(tool.expect("a tool"))
}

#[test]
fn mcp_025_the_switch_asks_before_each_destructive_tool_and_a_choice_still_wins() {
    let catalogue = catalogue();
    let mut permissions = Permissions {
        ask_destructive: true,
        ..Permissions::default()
    };
    for tool in &catalogue {
        let asks = tool.definition.destructive();
        let expected = if asks { State::Ask } else { State::Allow };
        assert_eq!(permissions.state(tool), expected, "{}", tool.name);
    }
    permissions.choose(DELETE, State::Allow);
    permissions.choose("anima_session_end", State::Off);
    assert_eq!(state(&permissions, DELETE), State::Allow);
    assert_eq!(state(&permissions, "anima_session_end"), State::Off);
    permissions.change = Some(State::Off);
    assert_eq!(state(&permissions, "anima_device_delete"), State::Off);
    let back = Permissions::from_saved(&permissions.to_saved(), &catalogue).ok();
    assert_eq!(back, Some(permissions));
}

#[test]
fn mcp_025_what_stops_or_loses_something_is_destructive() {
    let destructive: Vec<&str> = (catalogue().iter())
        .filter(|tool| tool.definition.destructive())
        .map(|tool| tool.name)
        .collect();
    for name in [
        DELETE,
        "anima_application_back",
        "anima_container_action",
        "anima_job_stop",
        "anima_place_merge",
        "anima_project_group_delete",
        "anima_retention_set",
    ] {
        assert!(destructive.contains(&name), "{name}");
    }
    for name in catalogue().iter().map(|tool| tool.name) {
        let deletes = name.ends_with("_delete") || name.ends_with("_forget");
        assert!(!deletes || destructive.contains(&name), "{name}");
    }
}

#[test]
fn mcp_025_allowing_every_change_tool_turns_the_switch_off() {
    let catalogue = catalogue();
    let on = Permissions {
        ask_destructive: true,
        ..Permissions::default()
    };
    let reads = Scope {
        set: None,
        kind: Some(Kind::Read),
    };
    for (state, scope, kept) in [
        (State::Allow, Scope::default(), false),
        (State::Ask, Scope::default(), true),
        (State::Allow, reads, true),
    ] {
        let mut permissions = on.clone();
        permissions.choose_all(state, scope, &catalogue);
        assert_eq!(permissions.ask_destructive, kept, "{state:?} {scope:?}");
    }
}

#[test]
fn mcp_024_nothing_saved_allows_read_and_change_tools() {
    let none = Permissions::default();
    assert_eq!(state(&none, "anima_device_get"), State::Allow);
    assert_eq!(state(&none, UPDATE), State::Allow);
    assert_eq!(none.choice(UPDATE, Kind::Change), None);
}

#[test]
fn mcp_012_the_saved_form_round_trips_and_keeps_unknown_tool_names() {
    let mut permissions = Permissions {
        change: Some(State::Ask),
        ..Permissions::default()
    };
    permissions.choose(UPDATE, State::Allow);
    permissions.choose("anima_removed_later", State::Off);
    let saved = permissions.to_saved();
    assert_eq!(saved.change.as_deref(), Some("ask"));
    assert_eq!(saved.read, None);
    let text = serde_json::to_string(&saved).unwrap_or_default();
    assert!(
        !text.contains("toolsets") && !text.contains("write"),
        "{text}"
    );
    let back = Permissions::from_saved(&saved, &catalogue()).ok();
    assert_eq!(back, Some(permissions));
}

#[test]
fn mcp_012_the_form_before_it_becomes_explicit_choices() {
    let old = McpPermissions {
        toolsets: vec!["devices".to_owned(), "checks".to_owned()],
        write: vec!["checks".to_owned()],
        ..McpPermissions::default()
    };
    let permissions = Permissions::from_saved(&old, &catalogue()).expect("valid");
    assert_eq!(state(&permissions, UPDATE), State::Allow);
    assert_eq!(state(&permissions, "anima_device_create"), State::Off);
    assert_eq!(state(&permissions, "anima_vpn_status"), State::Off);
    assert_eq!(state(&permissions, "anima_device_get"), State::Allow);
}

#[test]
fn mcp_012_a_saved_name_that_does_not_exist_is_refused() {
    let wrong = McpPermissions {
        change: Some("sometimes".to_owned()),
        ..McpPermissions::default()
    };
    let error = Permissions::from_saved(&wrong, &catalogue()).expect_err("unknown state");
    assert!(error.to_string().contains("allow, ask, off"), "{error}");
}

#[test]
fn mcp_014_a_bulk_choice_without_a_set_moves_the_default_and_clears_choices() {
    let catalogue = catalogue();
    let mut permissions = Permissions::default();
    permissions.choose(UPDATE, State::Allow);
    permissions.choose("anima_device_get", State::Off);
    let change = Scope {
        set: None,
        kind: Some(Kind::Change),
    };
    permissions.choose_all(State::Ask, change, &catalogue);
    assert_eq!(permissions.change, Some(State::Ask));
    assert_eq!(state(&permissions, UPDATE), State::Ask);
    assert_eq!(state(&permissions, "anima_device_get"), State::Off);
    assert_eq!(permissions.read, None);
}

#[test]
fn mcp_014_a_bulk_choice_for_one_set_saves_each_of_its_tools() {
    let catalogue = catalogue();
    let mut permissions = Permissions::default();
    let checks = Scope {
        set: Some(ToolSet::Checks),
        kind: None,
    };
    permissions.choose_all(State::Ask, checks, &catalogue);
    assert_eq!(permissions.change, None);
    assert_eq!(state(&permissions, UPDATE), State::Ask);
    assert_eq!(state(&permissions, "anima_device_create"), State::Allow);
}

#[test]
fn mcp_014_names_are_tools_or_sets_and_unknown_names_list_the_valid_ones() {
    let catalogue = catalogue();
    let asked = vec!["vpn".to_owned(), UPDATE.to_owned()];
    let tools = resolve(&asked, &catalogue).expect("known");
    assert_eq!(
        tools,
        vec!["anima_vpn_status", "anima_vpn_approve_route", UPDATE]
    );
    let error = resolve(&["printers".to_owned()], &catalogue).expect_err("unknown");
    let text = error.to_string();
    assert!(
        text.contains("retention") && text.contains(UPDATE),
        "{text}"
    );
}
