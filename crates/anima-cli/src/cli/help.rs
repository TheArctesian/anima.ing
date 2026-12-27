//! `anima --help`: the commands under the group that owns them, in the colours of the other output.

use clap::builder::Styles;
use clap::builder::styling::{AnsiColor, Style};
use clap::{Command, CommandFactory as _, Subcommand};

use super::Cli;
use super::fleet::FleetCommand;
use super::hub_records::HubRecordCommand;
use super::program::ProgramCommand;
use super::shared_records::SharedRecordCommand;

const HEADING: Style = Style::new().bold();
const LITERAL: Style = AnsiColor::Cyan.on_default();

/// `clap` leaves the colours out for a pipe, for `NO_COLOR` and for a `dumb` terminal (CMD-027).
const STYLES: Styles = Styles::styled()
    .header(HEADING)
    .usage(HEADING)
    .literal(LITERAL)
    .placeholder(Style::new())
    .valid(LITERAL);

struct Group {
    heading: &'static str,
    commands: Command,
}

pub(super) fn command() -> Command {
    Cli::command().styles(STYLES).help_template(template())
}

fn groups() -> [Group; 4] {
    [
        group::<FleetCommand>("Fleet"),
        group::<HubRecordCommand>("Hub records"),
        group::<SharedRecordCommand>("Shared records"),
        group::<ProgramCommand>("This program"),
    ]
}

fn group<T: Subcommand>(heading: &'static str) -> Group {
    Group {
        heading,
        commands: T::augment_subcommands(Command::new("anima")),
    }
}

fn template() -> String {
    let groups = groups();
    let shown = |command: &&Command| !command.is_hide_set();
    let width = groups
        .iter()
        .flat_map(|group| group.commands.get_subcommands().filter(shown))
        .map(|command| command.get_name().len())
        .max()
        .unwrap_or_default();
    let row = |command: &Command| {
        let name = command.get_name();
        let pad = " ".repeat(width - name.len());
        let about = command.get_about().map(ToString::to_string);
        let about = without_verbs(&about.unwrap_or_default());
        let aliases: Vec<&str> = command.get_visible_aliases().collect();
        let aliases = if aliases.is_empty() {
            String::new()
        } else {
            format!(" [alias: {}]", aliases.join(", "))
        };
        format!("  {LITERAL}{name}{LITERAL:#}{pad}  {about}{aliases}\n")
    };
    let listed: Vec<String> = groups
        .iter()
        .map(|group| {
            let listed = group.commands.get_subcommands().filter(shown);
            let rows = listed.map(row).collect::<Vec<_>>().concat();
            format!("{HEADING}{}:{HEADING:#}\n{rows}\n", group.heading)
        })
        .collect();
    let listed = listed.concat();
    format!(
        "{{about-with-newline}}\n{{usage-heading}} {{usage}}\n\n{listed}{HEADING}Options:{HEADING:#}\n{{options}}\n\n\
         Run {LITERAL}anima <COMMAND> --help{LITERAL:#} for the commands of a group.\n"
    )
}

/// The help of each command lists its own verbs, so the brackets that repeat them go.
fn without_verbs(about: &str) -> String {
    let mut kept = String::new();
    let mut rest = about;
    while let Some((before, after)) = rest.split_once(" (") {
        kept.push_str(before);
        rest = after.split_once(')').map_or("", |(_, after)| after);
    }
    kept + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_020_the_help_names_each_command_once() {
        let help = command().render_help().to_string();
        for listed in Cli::command().get_subcommands() {
            let row = format!("\n  {} ", listed.get_name());
            let expected = usize::from(!listed.is_hide_set());
            assert_eq!(help.matches(&row).count(), expected, "{row:?} in {help}");
        }
        assert!(help.contains("Usage: anima [OPTIONS] <COMMAND>"), "{help}");
        assert!(help.contains("--no-input"), "{help}");
    }

    #[test]
    fn cmd_020_an_about_line_loses_only_its_brackets() {
        assert_eq!(without_verbs("Sites (list, create)"), "Sites");
        assert_eq!(
            without_verbs("The library (list) and the copies (pull); no hub"),
            "The library and the copies; no hub"
        );
        assert_eq!(without_verbs("Named hubs"), "Named hubs");
    }
}
