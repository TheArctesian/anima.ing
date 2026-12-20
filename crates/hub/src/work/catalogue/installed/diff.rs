//! The change of one recipe file between the install and the offered update, as a unified diff
//! of its lines (HOST-068, task H320). Pure: it reads only the two texts. The recipe files hold
//! no secret, and the environment file of the machine is never one of them.

/// The lines of context around each change.
const CONTEXT: usize = 3;
/// The most cells of the table of the longest common lines; past it, the changed middle of the
/// file is given as removed, then added.
const LARGEST_TABLE: usize = 1 << 22;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edit {
    Same,
    Removed,
    Added,
}

/// The unified diff of `before` (named `names.0`) against `after` (named `names.1`), with three
/// lines of context; empty when the two have the same lines.
#[must_use]
pub fn unified(before: &str, after: &str, names: (&str, &str)) -> String {
    let (before, after): (Vec<&str>, Vec<&str>) =
        (before.lines().collect(), after.lines().collect());
    let edits = script(&before, &after);
    if edits.iter().all(|(edit, _)| *edit == Edit::Same) {
        return String::new();
    }
    let mut text = format!("--- {}\n+++ {}\n", names.0, names.1);
    for (start, end) in hunks(&edits) {
        text.push_str(&hunk(&edits, start, end));
    }
    text
}

/// The edits that turn `before` into `after`: the common first and last lines are the same,
/// and the middle follows the longest common lines.
fn script<'a>(before: &[&'a str], after: &[&'a str]) -> Vec<(Edit, &'a str)> {
    let first = before
        .iter()
        .zip(after)
        .take_while(|(one, other)| one == other)
        .count();
    let (before_rest, after_rest) = (&before[first..], &after[first..]);
    let last = (before_rest.iter().rev())
        .zip(after_rest.iter().rev())
        .take_while(|(one, other)| one == other)
        .count();
    let (kept_before, kept_after) = (before_rest.len() - last, after_rest.len() - last);
    let mut edits: Vec<(Edit, &str)> = before[..first]
        .iter()
        .map(|line| (Edit::Same, *line))
        .collect();
    edits.extend(middle(
        &before_rest[..kept_before],
        &after_rest[..kept_after],
    ));
    edits.extend(
        before_rest[kept_before..]
            .iter()
            .map(|line| (Edit::Same, *line)),
    );
    edits
}

/// The edits of the changed middle, from the table of the longest common lines.
fn middle<'a>(before: &[&'a str], after: &[&'a str]) -> Vec<(Edit, &'a str)> {
    let removed = |lines: &[&'a str]| {
        lines
            .iter()
            .map(|line| (Edit::Removed, *line))
            .collect::<Vec<_>>()
    };
    let added = |lines: &[&'a str]| {
        lines
            .iter()
            .map(|line| (Edit::Added, *line))
            .collect::<Vec<_>>()
    };
    if (before.len() + 1).saturating_mul(after.len() + 1) > LARGEST_TABLE {
        let mut edits = removed(before);
        edits.extend(added(after));
        return edits;
    }
    let width = after.len() + 1;
    let mut longest = vec![0_u32; (before.len() + 1) * width];
    for one in (0..before.len()).rev() {
        for other in (0..after.len()).rev() {
            longest[one * width + other] = if before[one] == after[other] {
                longest[(one + 1) * width + other + 1] + 1
            } else {
                longest[(one + 1) * width + other].max(longest[one * width + other + 1])
            };
        }
    }
    let (mut one, mut other, mut edits) = (0, 0, Vec::new());
    while one < before.len() && other < after.len() {
        if before[one] == after[other] {
            edits.push((Edit::Same, before[one]));
            (one, other) = (one + 1, other + 1);
        } else if longest[(one + 1) * width + other] >= longest[one * width + other + 1] {
            edits.push((Edit::Removed, before[one]));
            one += 1;
        } else {
            edits.push((Edit::Added, after[other]));
            other += 1;
        }
    }
    edits.extend(removed(&before[one..]));
    edits.extend(added(&after[other..]));
    edits
}

/// The ranges of `edits` that each hunk covers: each change with its context, joined when they
/// touch.
fn hunks(edits: &[(Edit, &str)]) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let changed = (edits.iter().enumerate()).filter(|(_, (edit, _))| *edit != Edit::Same);
    for (at, _) in changed {
        let (start, end) = (
            at.saturating_sub(CONTEXT),
            (at + 1 + CONTEXT).min(edits.len()),
        );
        match ranges.last_mut() {
            Some(last) if start <= last.1 => last.1 = end,
            _ => ranges.push((start, end)),
        }
    }
    ranges
}

/// One hunk: its header with the lines of each file that it covers, then its lines.
fn hunk(edits: &[(Edit, &str)], start: usize, end: usize) -> String {
    let count = |range: &[(Edit, &str)], left_out: Edit| {
        range.iter().filter(|(edit, _)| *edit != left_out).count()
    };
    let (old_start, new_start) = (
        count(&edits[..start], Edit::Added),
        count(&edits[..start], Edit::Removed),
    );
    let range = &edits[start..end];
    let (old_count, new_count) = (count(range, Edit::Added), count(range, Edit::Removed));
    let mut text = format!(
        "@@ -{} +{} @@\n",
        span(old_start, old_count),
        span(new_start, new_count)
    );
    for (edit, line) in range {
        let mark = match edit {
            Edit::Same => ' ',
            Edit::Removed => '-',
            Edit::Added => '+',
        };
        text.push(mark);
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// The lines of one file in a hunk header: `start,count` from line 1, or the line before an
/// empty range.
fn span(before: usize, count: usize) -> String {
    match count {
        0 => format!("{before},0"),
        1 => (before + 1).to_string(),
        _ => format!("{},{count}", before + 1),
    }
}
