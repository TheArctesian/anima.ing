//! The commands that set a computer up: `install` and `applications`.

use super::*;

#[test]
fn met_019_install_is_for_the_user_unless_system_is_given() {
    for (line, target, hosting) in [
        ("install", Target::User, true),
        ("install --system", Target::System, true),
        ("install --no-hosting", Target::User, false),
        ("install --system --no-hosting", Target::System, false),
    ] {
        assert!(
            matches!(
                parse(args(line)),
                Ok(Command::Install { target: found, hosting: asked })
                    if found == target && asked == hosting
            ),
            "{line}"
        );
    }
    for line in [
        "install --user",
        "install --system now",
        "install system",
        "install --system --system",
    ] {
        assert!(matches!(parse(args(line)), Err(CliError::Usage)), "{line}");
    }
}

#[test]
fn h32_applications_takes_on_or_off_with_the_dialog_or_the_state() {
    for (line, expected) in [
        (
            "applications on",
            Applications::Turn {
                on: true,
                dialog: false,
            },
        ),
        (
            "applications off",
            Applications::Turn {
                on: false,
                dialog: false,
            },
        ),
        (
            "applications on --dialog",
            Applications::Turn {
                on: true,
                dialog: true,
            },
        ),
        (
            "applications off --dialog",
            Applications::Turn {
                on: false,
                dialog: true,
            },
        ),
        ("applications state", Applications::State),
        ("applications setup", Applications::SetUp),
        (
            "applications setup --user 1001",
            Applications::SetUpFor(1001),
        ),
    ] {
        assert!(
            matches!(parse(args(line)), Ok(Command::Applications(found)) if found == expected),
            "{line}"
        );
    }
    for line in [
        "applications",
        "applications yes",
        "applications on --user 1",
        "applications on --dialog --dialog",
        "applications state --dialog",
        "applications setup --dialog",
        "applications setup --user",
        "applications setup --user 0",
        "applications setup --user anima",
        "applications setup --user 1001 now",
        "applications --dialog on",
    ] {
        assert!(matches!(parse(args(line)), Err(CliError::Usage)), "{line}");
    }
}
