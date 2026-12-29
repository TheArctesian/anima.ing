use compose_rules::Node;

use super::Error;

pub(super) fn write(document: &Node) -> Result<String, Error> {
    serde_json::to_string_pretty(document).map_err(|_| Error::ComposeOutput)
}

pub(super) fn field(key: &str, value: &str) -> (String, Node) {
    (key.to_owned(), Node::Text(value.to_owned()))
}
