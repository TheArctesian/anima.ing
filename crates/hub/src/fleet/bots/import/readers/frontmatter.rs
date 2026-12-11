//! Markdown with YAML frontmatter, the form of the agent files of Claude Code, Grok, GitHub
//! Copilot and `OpenCode`, and of `IDENTITY.md` of `OpenClaw`: a block between two `---` lines at the
//! top, then the body.

use super::yaml::{self, Node};

/// The frontmatter and the body of a Markdown file.
pub(super) struct Page<'a> {
    /// [`Node::Null`] when the file has no frontmatter.
    pub fields: Node,
    pub body: &'a str,
}

/// The frontmatter of `text` and its body; `None` when the frontmatter is not YAML or not a map.
pub(super) fn read(text: &str) -> Option<Page<'_>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return Some(Page {
            fields: Node::Null,
            body: text,
        });
    };
    let (block, body) = split(rest)?;
    let fields = yaml::read(block)?;
    matches!(fields, Node::Map(_) | Node::Null).then_some(Page { fields, body })
}

/// The block up to the line `---`, and the text after that line.
fn split(rest: &str) -> Option<(&str, &str)> {
    let mut start = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Some((&rest[..start], &rest[start + line.len()..]));
        }
        start += line.len();
    }
    None
}
