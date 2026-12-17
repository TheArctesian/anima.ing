//! What a read query asks of the hub: its root field, the variables it takes and its children.

use graphql_parser::query::{Definition, Field, OperationDefinition, Selection, Value};

/// The root field `name` of the one query in `query` that has it. Fails unless its arguments are
/// exactly `variables`, each passed as the variable of the same name.
pub fn root<'a>(query: &'a str, name: &str, variables: &[&str]) -> Field<'a, String> {
    let document = graphql_parser::parse_query::<String>(query).expect("a GraphQL query");
    let mut roots = document
        .definitions
        .into_iter()
        .filter_map(|definition| match definition {
            Definition::Operation(OperationDefinition::Query(operation)) => {
                match operation.selection_set.items.as_slice() {
                    [Selection::Field(root)] if root.name == name => Some(root.clone()),
                    _ => None,
                }
            }
            _ => None,
        });
    let root = roots
        .next()
        .unwrap_or_else(|| panic!("no query reads only {name}"));
    assert!(roots.next().is_none(), "two queries read {name}");
    let arguments: Vec<_> = variables
        .iter()
        .map(|variable| {
            (
                (*variable).to_owned(),
                Value::Variable((*variable).to_owned()),
            )
        })
        .collect();
    assert_eq!(root.arguments, arguments);
    root
}

/// The names selected under `parent`, in order. Fails on a fragment or a spread.
pub fn children<'a>(parent: &'a Field<'_, String>) -> Vec<&'a str> {
    parent
        .selection_set
        .items
        .iter()
        .map(|selection| match selection {
            Selection::Field(field) => field.name.as_str(),
            _ => panic!("an explicit projected field"),
        })
        .collect()
}

/// The field named `name` selected under `parent`.
pub fn child<'a, 'b>(parent: &'a Field<'b, String>, name: &str) -> &'a Field<'b, String> {
    parent
        .selection_set
        .items
        .iter()
        .find_map(|selection| match selection {
            Selection::Field(field) if field.name == name => Some(field),
            _ => None,
        })
        .expect("a selected child")
}
