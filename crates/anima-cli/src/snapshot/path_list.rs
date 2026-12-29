use std::fmt::Write as _;

const SHOWN: usize = 20;

#[must_use]
pub fn shown(paths: &[String]) -> String {
    let mut text = paths
        .iter()
        .take(SHOWN)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if paths.len() > SHOWN {
        let _ = write!(text, " and {} more", paths.len() - SHOWN);
    }
    text
}
