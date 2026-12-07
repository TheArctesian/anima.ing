//! The Markdown of the CLI reference: one section for each visible command, in the order of
//! `--help`, with a table of its own arguments and flags.

use std::fmt::Write as _;

use clap::{Arg, ArgAction, Command};

/// The flags that clap adds to each command; the page names them once, at the top.
const ADDED_BY_CLAP: [&str; 2] = ["help", "version"];

/// The command that clap adds to each command that has commands: `anima help devices`.
const HELP_COMMAND: &str = "help";

const HEAD: &str = "# CLI commands

This page lists each command of the `anima` command line, with its arguments and its flags.

Do not edit this page: it is generated from the help text of `anima`. \
Run `anima <command> --help`, or `anima help <command>`, to see the same text in a terminal.

Each command also takes `-h` or `--help` (print the help) and `-V` or `--version` \
(print the version), and the global flags below.
";

/// A command that `--help` shows, with its path from `anima`.
pub struct Visible<'a> {
    pub path: String,
    pub command: &'a Command,
}

/// Each command that `--help` shows, depth first, in the order of `--help` (UDOC-024).
pub fn visible(root: &Command) -> Vec<Visible<'_>> {
    let mut found = Vec::new();
    collect(root, root.get_name(), &mut found);
    found
}

fn collect<'a>(command: &'a Command, path: &str, found: &mut Vec<Visible<'a>>) {
    let mut children: Vec<&Command> = command
        .get_subcommands()
        .filter(|child| !child.is_hide_set() && child.get_name() != HELP_COMMAND)
        .collect();
    children.sort_by(|a, b| {
        (a.get_display_order(), a.get_name()).cmp(&(b.get_display_order(), b.get_name()))
    });
    for child in children {
        let child_path = format!("{path} {}", child.get_name());
        found.push(Visible {
            path: child_path.clone(),
            command: child,
        });
        collect(child, &child_path, found);
    }
}

/// The page for a built `anima` command.
pub fn render(root: &Command) -> String {
    let mut sections = vec![HEAD.trim_end().to_owned()];
    let globals: Vec<&Arg> = shown(root).collect();
    sections.push(format!("## Global flags\n\n{}", table(&globals)));
    for Visible { path, command } in visible(root) {
        let mut section = vec![format!("## {path}")];
        if let Some(about) = command.get_long_about().or_else(|| command.get_about()) {
            section.push(escaped(about.to_string().trim()));
        }
        let own: Vec<&Arg> = shown(command).filter(|arg| !arg.is_global_set()).collect();
        if !own.is_empty() {
            section.push(table(&own));
        }
        sections.push(section.join("\n\n"));
    }
    let mut page = sections.join("\n\n");
    page.push('\n');
    page
}

/// The arguments and flags of one command that `--help` shows, positional arguments first.
fn shown(command: &Command) -> impl Iterator<Item = &Arg> {
    let mut args: Vec<&Arg> = command
        .get_arguments()
        .filter(|arg| !arg.is_hide_set() && !ADDED_BY_CLAP.contains(&arg.get_id().as_str()))
        .collect();
    args.sort_by_key(|arg| {
        (
            !arg.is_positional(),
            arg.get_index(),
            arg.get_display_order(),
        )
    });
    args.into_iter()
}

fn table(args: &[&Arg]) -> String {
    let mut table = String::from("| Argument or flag | Description |\n| --- | --- |");
    for arg in args {
        let _ = write!(
            table,
            "\n| `{}` | {} |",
            signature(arg),
            cell(&description(arg))
        );
    }
    table
}

fn takes_values(arg: &Arg) -> bool {
    arg.get_action().takes_values()
}

fn signature(arg: &Arg) -> String {
    let values = arg.get_value_names().map_or_else(
        || format!("<{}>", arg.get_id().as_str().to_uppercase()),
        |names| {
            names
                .iter()
                .map(|name| format!("<{name}>"))
                .collect::<Vec<_>>()
                .join(" ")
        },
    );
    if arg.is_positional() {
        let many = arg
            .get_num_args()
            .is_some_and(|range| range.max_values() > 1);
        return if many { format!("{values}...") } else { values };
    }
    let mut names = Vec::new();
    if let Some(short) = arg.get_short() {
        names.push(format!("-{short}"));
    }
    if let Some(long) = arg.get_long() {
        names.push(format!("--{long}"));
    }
    let names = names.join(", ");
    if takes_values(arg) {
        format!("{names} {values}")
    } else {
        names
    }
}

fn description(arg: &Arg) -> String {
    let help = arg.get_long_help().or_else(|| arg.get_help());
    let mut parts: Vec<String> = help.map(ToString::to_string).into_iter().collect();
    if takes_values(arg) {
        let values: Vec<String> = arg
            .get_possible_values()
            .iter()
            .filter(|value| !value.is_hide_set())
            .map(|value| format!("`{}`", value.get_name()))
            .collect();
        if !values.is_empty() {
            parts.push(format!("Values: {}.", values.join(", ")));
        }
        let defaults: Vec<String> = arg
            .get_default_values()
            .iter()
            .map(|value| format!("`{}`", value.to_string_lossy()))
            .collect();
        if !defaults.is_empty() {
            parts.push(format!("Default: {}.", defaults.join(", ")));
        }
    }
    if let Some(name) = arg.get_env() {
        parts.push(format!("Environment: `{}`.", name.to_string_lossy()));
    }
    if matches!(arg.get_action(), ArgAction::Append | ArgAction::Count) {
        parts.push("You can give it more than once.".to_owned());
    }
    if arg.is_required_set() && !arg.is_positional() {
        parts.push("Required.".to_owned());
    }
    parts.join(" ")
}

/// Help text as Markdown text: an angle bracket outside a code span is not the start of an HTML
/// tag. In a code span a backslash shows as it is, so the text there stays as it is.
fn escaped(text: &str) -> String {
    text.split('`')
        .enumerate()
        .map(|(part, piece)| {
            if part % 2 == 1 {
                piece.to_owned()
            } else {
                piece.replace('<', "\\<").replace('>', "\\>")
            }
        })
        .collect::<Vec<_>>()
        .join("`")
}

/// One table cell: one line, with each `|` escaped.
fn cell(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    escaped(&line).replace('|', "\\|")
}
