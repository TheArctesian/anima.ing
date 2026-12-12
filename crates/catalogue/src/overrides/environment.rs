use compose_rules::Node;

use super::{Field, Refusal, Slot, Value, document};
use crate::entry::Anima;

pub(super) fn validate(
    slot: &Slot,
    anima: &Anima,
    node: &Node,
    environment: &str,
) -> Result<(), Refusal> {
    let binding = slot.field.binding().ok_or(Refusal::UnreviewedRecipe)?;
    let variable = &binding.variable;
    let exact = format!("${{{variable}}}");
    let fallback = format!("${{{variable}:-");
    let template = node
        .get("services")
        .and_then(|services| services.get(&binding.service))
        .and_then(|service| service.get("environment"))
        .and_then(|fields| fields.get(&binding.key))
        .and_then(Node::text);
    let default = slot
        .field
        .encoded(&slot.field.default_value())
        .ok_or(Refusal::UnreviewedRecipe)?;
    let stored = environment
        .split('\n')
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| *name == variable)
        .map(|(_, value)| value);
    if template != Some(exact.as_str())
        || references(node, &exact, &fallback) != 1
        || stored != Some(default.as_str())
        || anima.generated.contains(variable)
    {
        return Err(Refusal::UnreviewedRecipe);
    }
    Ok(())
}

fn references(node: &Node, exact: &str, fallback: &str) -> usize {
    match node {
        Node::Null => 0,
        Node::Text(text) => text.matches(exact).count() + text.matches(fallback).count(),
        Node::List(items) => items
            .iter()
            .map(|item| references(item, exact, fallback))
            .sum(),
        Node::Map(fields) => fields
            .iter()
            .map(|(_, item)| references(item, exact, fallback))
            .sum(),
    }
}

pub(super) fn replace(
    field: &Field,
    value: &Value,
    expected: &mut Node,
    environment: &mut String,
) -> Result<(), Refusal> {
    let binding = field.binding().ok_or(Refusal::InvalidChanges)?;
    let selected = field.encoded(value).ok_or(Refusal::InvalidChanges)?;
    let expected = document::service_mut(expected, &binding.service)
        .and_then(|service| document::get_mut(service, "environment"))
        .and_then(|fields| document::get_mut(fields, &binding.key))
        .ok_or(Refusal::InvalidFiles)?;
    let prefix = format!("{}=", binding.variable);
    let mut output = String::with_capacity(environment.len() + selected.len());
    for line in environment.split_inclusive('\n') {
        if line.starts_with(&prefix) {
            output.push_str(&prefix);
            output.push_str(&selected);
            if line.ends_with('\n') {
                output.push('\n');
            }
        } else {
            output.push_str(line);
        }
    }
    *expected = Node::Text(selected);
    *environment = output;
    Ok(())
}
