//! A YAML reader for hostile text: parser events one at a time into a tree, stopped at a fixed
//! depth and count. An alias is one node and is never expanded, so a "billion laughs" file stays
//! small. Nothing is executed, and no tag is resolved.

use yaml_rust2::{Event, parser::Parser, scanner::TScalarStyle};

const DEEPEST: usize = 32;
const MOST_EVENTS: usize = 50_000;

/// One node of a YAML document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Node {
    Null,
    Text(String),
    List(Vec<Node>),
    /// Each key and value in the order of the file.
    Map(Vec<(Node, Node)>),
    Alias,
}

impl Node {
    /// The value of the key `key` of a map.
    pub(super) fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Map(entries) => entries
                .iter()
                .find(|(name, _)| name.text() == Some(key))
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// The text of a scalar.
    pub(super) fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Each key of a map, as text; `None` for a key that is not a scalar.
    pub(super) fn keys(&self) -> Vec<Option<&str>> {
        match self {
            Self::Map(entries) => entries.iter().map(|(key, _)| key.text()).collect(),
            _ => Vec::new(),
        }
    }

    /// The items of a list, or this node alone.
    pub(super) fn items(&self) -> Vec<&Self> {
        match self {
            Self::List(items) => items.iter().collect(),
            other => vec![other],
        }
    }
}

enum Open {
    List(Vec<Node>),
    Map(Vec<(Node, Node)>, Option<Node>),
}

#[derive(Default)]
struct Tree {
    open: Vec<Open>,
    root: Option<Node>,
}

impl Tree {
    fn put(&mut self, node: Node) {
        match self.open.last_mut() {
            None => self.root = Some(node),
            Some(Open::List(items)) => items.push(node),
            Some(Open::Map(entries, key)) => match key.take() {
                Some(key) => entries.push((key, node)),
                None => *key = Some(node),
            },
        }
    }

    fn open(&mut self, open: Open) -> Option<()> {
        (self.open.len() < DEEPEST).then(|| self.open.push(open))
    }

    fn close(&mut self) {
        if let Some(open) = self.open.pop() {
            let node = match open {
                Open::List(items) => Node::List(items),
                Open::Map(entries, _) => Node::Map(entries),
            };
            self.put(node);
        }
    }
}

fn scalar(text: String, style: TScalarStyle) -> Node {
    let plain = style == TScalarStyle::Plain;
    if plain && matches!(text.as_str(), "" | "~" | "null" | "Null" | "NULL") {
        Node::Null
    } else {
        Node::Text(text)
    }
}

/// The first document of `text`; `None` for text that is not YAML, too deep or too long. An
/// empty text is [`Node::Null`].
pub(super) fn read(text: &str) -> Option<Node> {
    let mut parser = Parser::new_from_str(text);
    let mut tree = Tree::default();
    for _ in 0..MOST_EVENTS {
        let (event, _) = parser.next_token().ok()?;
        match event {
            Event::StreamEnd | Event::DocumentEnd => return Some(tree.root.unwrap_or(Node::Null)),
            Event::Alias(_) => tree.put(Node::Alias),
            Event::Scalar(text, style, ..) => tree.put(scalar(text, style)),
            Event::SequenceStart(..) => tree.open(Open::List(Vec::new()))?,
            Event::MappingStart(..) => tree.open(Open::Map(Vec::new(), None))?,
            Event::SequenceEnd | Event::MappingEnd => tree.close(),
            Event::Nothing | Event::StreamStart | Event::DocumentStart => {}
        }
    }
    None
}
