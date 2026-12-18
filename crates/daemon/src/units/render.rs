//! The binary's path is checked before it goes into a unit text (MET-019).

use std::path::Path;

use super::{LAUNCH_AGENT, SYSTEMD_SYSTEM, SYSTEMD_USER};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unit {
    SystemdUser,
    SystemdSystem,
    LaunchAgent,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum RenderError {
    #[error(
        "the daemon's path must be absolute and use only letters, digits and / . _ + - (systemd and launchd read other characters as syntax)"
    )]
    Path,
    #[error("the unit text no longer holds the binary's path exactly once: fix the template")]
    Template,
}

/// Absolute, and made only of characters that systemd and XML never treat as syntax.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Program<'a>(&'a str);

impl<'a> Program<'a> {
    /// # Errors
    /// [`RenderError::Path`] for a path that is not absolute and plain.
    pub(super) fn parse(path: &'a Path) -> Result<Self, RenderError> {
        let text = path.to_str().ok_or(RenderError::Path)?;
        let plain = text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/._+-".contains(&b));
        let clean = path.is_absolute()
            && plain
            && !text.ends_with('/')
            && text.split('/').all(|part| part != "..");
        if clean {
            Ok(Self(text))
        } else {
            Err(RenderError::Path)
        }
    }

    #[must_use]
    pub(super) const fn as_str(&self) -> &str {
        self.0
    }
}

struct Slot {
    template: &'static str,
    before: &'static str,
    placeholder: &'static str,
    after: &'static str,
}

const fn slot(unit: Unit) -> Slot {
    match unit {
        Unit::SystemdUser => Slot {
            template: SYSTEMD_USER,
            before: "ExecStart=",
            placeholder: "%h/.local/bin/anima-daemon",
            after: " run\n",
        },
        Unit::SystemdSystem => Slot {
            template: SYSTEMD_SYSTEM,
            before: "ExecStart=",
            placeholder: "/usr/local/bin/anima-daemon",
            after: " run\n",
        },
        Unit::LaunchAgent => Slot {
            template: LAUNCH_AGENT,
            before: "<string>",
            placeholder: "/usr/local/bin/anima-daemon",
            after: "</string>",
        },
    }
}

/// # Errors
/// [`RenderError::Template`] when the template does not hold the placeholder exactly once.
pub(super) fn render(unit: Unit, program: &Program<'_>) -> Result<String, RenderError> {
    fill(&slot(unit), program)
}

/// The system unit text that starts `program`, for the bootstrap of task U28, which is built for
/// Linux only.
///
/// # Errors
/// [`RenderError`] for a path that is not absolute and plain, or a broken template.
#[cfg(target_os = "linux")]
pub(crate) fn system_unit(program: &Path) -> Result<String, RenderError> {
    render(Unit::SystemdSystem, &Program::parse(program)?)
}

/// Whether the unit text `text` starts `program` where `unit` names its program.
pub(super) fn starts(unit: Unit, text: &str, program: &Program<'_>) -> bool {
    let slot = slot(unit);
    text.contains(&format!(
        "{}{}{}",
        slot.before,
        program.as_str(),
        slot.after
    ))
}

fn fill(slot: &Slot, program: &Program<'_>) -> Result<String, RenderError> {
    let marked = format!("{}{}{}", slot.before, slot.placeholder, slot.after);
    if slot.template.matches(&marked).count() != 1 {
        return Err(RenderError::Template);
    }
    let filled = format!("{}{}{}", slot.before, program.as_str(), slot.after);
    Ok(slot.template.replacen(&marked, &filled, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(text: &str) -> Result<Program<'_>, RenderError> {
        Program::parse(Path::new(text))
    }

    #[test]
    fn met_019_each_unit_holds_the_path_once_where_the_binary_runs() {
        let path = program("/opt/anima/bin/anima-daemon").expect("a path");
        for unit in [Unit::SystemdUser, Unit::SystemdSystem] {
            let text = render(unit, &path).expect("renders");
            assert_eq!(text.matches("/opt/anima/bin/anima-daemon").count(), 1);
            assert!(text.contains("\nExecStart=/opt/anima/bin/anima-daemon run\n"));
            assert!(!text.contains("/usr/local/bin") && !text.contains("%h/.local"));
        }
        let text = render(Unit::LaunchAgent, &path).expect("renders");
        let list = plist::Value::from_reader_xml(text.as_bytes()).expect("a property list");
        let arguments: Vec<&str> = list
            .as_dictionary()
            .and_then(|dict| dict.get("ProgramArguments"))
            .and_then(plist::Value::as_array)
            .expect("arguments")
            .iter()
            .filter_map(plist::Value::as_string)
            .collect();
        assert_eq!(arguments, ["/opt/anima/bin/anima-daemon", "run"]);
    }

    #[test]
    fn met_019_the_launch_agent_asks_the_daemon_for_its_log_file() {
        use crate::report::log_file::{self, LOG_VARIABLE};
        let path = program("/opt/anima/bin/anima-daemon").expect("a path");
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("ing.anima.daemon.plist");
        std::fs::write(&file, render(Unit::LaunchAgent, &path).expect("renders")).expect("writes");
        let list = plist::Value::from_file(&file).expect("a property list");
        let variable = list
            .as_dictionary()
            .and_then(|dict| dict.get("EnvironmentVariables"))
            .and_then(plist::Value::as_dictionary)
            .and_then(|variables| variables.get(LOG_VARIABLE))
            .and_then(plist::Value::as_string)
            .map(str::to_owned);
        let env = |name: &str| match name {
            "HOME" => Some("/Users/me".to_owned()),
            _ if name == LOG_VARIABLE => variable.clone(),
            _ => None,
        };
        assert_eq!(
            log_file::path(env, true),
            Some("/Users/me/Library/Logs/Anima/anima-daemon.log".into())
        );
        for unit in [Unit::SystemdUser, Unit::SystemdSystem] {
            let text = render(unit, &path).expect("renders");
            assert!(
                !text.contains("StandardError=") && !text.contains("StandardOutput="),
                "a systemd unit leaves its log to the journal"
            );
        }
    }

    #[test]
    fn met_019_the_rest_of_each_unit_is_left_as_it_was() {
        let path = program("/usr/local/bin/anima-daemon").expect("a path");
        for (unit, template) in [
            (Unit::SystemdSystem, SYSTEMD_SYSTEM),
            (Unit::LaunchAgent, LAUNCH_AGENT),
        ] {
            assert_eq!(render(unit, &path).as_deref(), Ok(template));
        }
    }

    #[test]
    fn met_019_a_hostile_or_odd_path_is_refused() {
        for text in [
            "anima-daemon",
            "./anima-daemon",
            "",
            "/",
            "/opt/anima-daemon/",
            "/opt/../bin/anima-daemon",
            "/opt/a\nExecStartPre=/bin/sh/anima-daemon",
            "/opt/a b/anima-daemon",
            "/opt/%h/anima-daemon",
            "/opt/$HOME/anima-daemon",
            "/opt/\"x\"/anima-daemon",
            "/opt/a\\b/anima-daemon",
            "/opt/<x>/anima-daemon",
            "/opt/a&b/anima-daemon",
            "/opt/anima-daemon (deleted)",
        ] {
            assert_eq!(program(text), Err(RenderError::Path), "{text:?}");
        }
        assert!(Program::parse(Path::new("/home/me/.local/bin/anima-daemon")).is_ok());
    }

    #[test]
    fn met_019_a_template_without_the_path_once_is_an_error_not_a_silent_copy() {
        let path = program("/opt/anima-daemon").expect("a path");
        for template in [
            "[Service]\nExecStart=/somewhere/else run\n",
            "ExecStart=/usr/local/bin/anima-daemon run\nExecStart=/usr/local/bin/anima-daemon run\n",
        ] {
            let slot = Slot {
                template,
                ..slot(Unit::SystemdSystem)
            };
            assert_eq!(fill(&slot, &path), Err(RenderError::Template));
        }
    }
}
