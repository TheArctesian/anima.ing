//! Where the cells go: columns when they fit, and no value cut when they do not.

use super::Cell;
use crate::output::look::{Look, Tone};

const GAP: &str = "  ";
/// A narrower last column is not worth reading; the rows change shape instead.
const LEAST_WRAPPED: usize = 16;

/// One cell as it is drawn.
struct Drawn {
    text: String,
    tone: Tone,
}

type Row = Vec<Drawn>;

pub(super) fn render(header: &[&'static str], rows: &[Vec<Cell>], look: Look) -> String {
    let body: Vec<Row> = rows
        .iter()
        .map(|cells| drawn(header, cells, look))
        .collect();
    if header.is_empty() {
        return columns(&body.iter().map(Vec::as_slice).collect::<Vec<_>>(), look);
    }
    let top: Row = header.iter().map(|name| label(name)).collect();
    let all: Vec<&[Drawn]> = std::iter::once(&top)
        .chain(&body)
        .map(Vec::as_slice)
        .collect();
    let last = header.len() - 1;
    let widths = widths(&all);
    let before: usize = widths[..last].iter().map(|width| width + GAP.len()).sum();
    if look.fits(before + widths[last]) {
        return columns(&all, look);
    }
    if look.fits(before + longest_word(&all, last).max(LEAST_WRAPPED)) {
        return wrapped(&all, before, look);
    }
    let own_line = 2 * GAP.len() + width(header[last]) + widths[last];
    if last > 0 && look.fits(before - GAP.len()) && look.fits(own_line) {
        return last_below(&all, last, look);
    }
    stacked(header, &body, look)
}

fn label(name: &str) -> Drawn {
    Drawn {
        text: name.to_owned(),
        tone: Tone::Muted,
    }
}

fn drawn(header: &[&'static str], cells: &[Cell], look: Look) -> Row {
    let draw = |(index, cell): (usize, &Cell)| Drawn {
        text: cell.shown(look.symbols),
        tone: match (cell.tone, header.get(index)) {
            (Tone::Plain, Some(&"NAME")) => Tone::Strong,
            (Tone::Plain, Some(&"ID")) => Tone::Muted,
            (tone, _) => tone,
        },
    };
    cells.iter().enumerate().map(draw).collect()
}

fn width(text: &str) -> usize {
    text.chars().count()
}

fn widths(rows: &[&[Drawn]]) -> Vec<usize> {
    let count = rows.iter().map(|row| row.len()).max().unwrap_or_default();
    let widest = |index: usize| {
        rows.iter()
            .filter_map(|row| row.get(index))
            .map(|cell| width(&cell.text))
            .max()
    };
    (0..count)
        .map(|index| widest(index).unwrap_or_default())
        .collect()
}

fn longest_word(rows: &[&[Drawn]], index: usize) -> usize {
    rows.iter()
        .filter_map(|row| row.get(index))
        .flat_map(|cell| cell.text.split_whitespace())
        .map(width)
        .max()
        .unwrap_or_default()
}

fn columns(rows: &[&[Drawn]], look: Look) -> String {
    let widths = widths(rows);
    let mut out = String::new();
    for row in rows {
        for (index, cell) in row.iter().enumerate() {
            out.push_str(&look.paint(&cell.text, cell.tone));
            if index + 1 < row.len() {
                out.push_str(&" ".repeat(widths[index] - width(&cell.text)));
                out.push_str(GAP);
            }
        }
        if !row.is_empty() {
            out.push('\n');
        }
    }
    out
}

/// The last column continues below itself, `indent` characters from the left.
fn wrapped(rows: &[&[Drawn]], indent: usize, look: Look) -> String {
    let room = look.columns.unwrap_or(usize::MAX) - indent;
    let mut broken: Vec<Row> = Vec::new();
    for row in rows {
        let mut line: Row = Vec::new();
        for (index, cell) in row.iter().enumerate() {
            let first = |text: String| Drawn {
                text,
                tone: cell.tone,
            };
            if index + 1 < rows[0].len() {
                line.push(first(cell.text.clone()));
                continue;
            }
            for text in words(&cell.text, room) {
                line.push(first(text));
                broken.push(std::mem::take(&mut line));
                line.extend((0..index).map(|_| label("")));
            }
            line.clear();
        }
        if !line.is_empty() {
            broken.push(line);
        }
    }
    columns(&broken.iter().map(Vec::as_slice).collect::<Vec<_>>(), look)
}

/// `text` in lines of at most `room` characters; always one line or more.
fn words(text: &str, room: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last_mut().expect("there is always a line");
        if line.is_empty() {
            line.push_str(word);
        } else if width(line) + 1 + width(word) <= room {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

/// The last column, usually an ID to copy, on a line of its own below each row.
fn last_below(rows: &[&[Drawn]], last: usize, look: Look) -> String {
    let short: Vec<&[Drawn]> = rows.iter().map(|row| &row[..row.len().min(last)]).collect();
    let above = columns(&short, look);
    let name = look.paint(&rows[0][last].text, Tone::Muted);
    let below = rows.iter().enumerate().map(|(index, row)| {
        row.get(last).filter(|_| index > 0).map(|cell| {
            let value = look.paint(&cell.text, cell.tone);
            format!("{GAP}{name}{GAP}{value}\n")
        })
    });
    above
        .split_inclusive('\n')
        .zip(below)
        .flat_map(|(line, below)| [line.to_owned(), below.unwrap_or_default()])
        .collect()
}

/// Each row as labels and values, with an empty line between two rows.
fn stacked(header: &[&'static str], body: &[Row], look: Look) -> String {
    let widest = header.iter().map(|name| width(name)).max();
    let widest = widest.unwrap_or_default();
    let record = |row: &Row| {
        let pairs = header.iter().zip(row);
        let lines: Vec<String> = pairs
            .filter(|(_, cell)| !cell.text.is_empty())
            .map(|(name, cell)| {
                let pad = " ".repeat(widest - width(name));
                let name = look.paint(name, Tone::Muted);
                let value = look.paint(&cell.text, cell.tone);
                format!("{name}{pad}{GAP}{value}\n")
            })
            .collect();
        lines.concat()
    };
    body.iter().map(record).collect::<Vec<_>>().join("\n")
}
