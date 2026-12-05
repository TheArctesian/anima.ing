//! The list of adopted Compose projects that a machine reports in its claim (contract K10 version
//! 0.6, Section 7, "The adopted list"). The applications program sends only what the hub accepts.

use serde::{Deserialize, Serialize};

/// The most bytes of the member `adopted` as UTF-8 JSON, as sent.
pub const MAX_ADOPTED_BYTES: usize = 64 * 1024;
pub const MAX_ADOPTED_PROJECTS: usize = 256;
pub const MAX_ADOPTED_FILES: usize = 16;
pub const MAX_ADOPTED_PATH_BYTES: usize = 1024;

/// The adopted projects of a machine; `complete` is false when the program left one out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdoptedList {
    pub complete: bool,
    pub projects: Vec<AdoptedProject>,
}

/// One adopted project with the paths recorded at its adoption.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdoptedProject {
    pub name: String,
    pub folder: String,
    pub files: Vec<String>,
}

impl AdoptedList {
    /// The projects that pass each check of the hub, by name, until the next one would make the
    /// member larger than [`MAX_ADOPTED_BYTES`].
    #[must_use]
    pub fn of(projects: impl IntoIterator<Item = AdoptedProject>) -> Self {
        let mut all: Vec<_> = projects.into_iter().collect();
        all.sort_by(|one, other| one.name.cmp(&other.name));
        all.dedup_by(|one, other| one.name == other.name);
        let mut list = Self {
            complete: true,
            projects: Vec::new(),
        };
        for project in all {
            if !project.reportable() || list.projects.len() == MAX_ADOPTED_PROJECTS {
                list.complete = false;
                continue;
            }
            list.projects.push(project);
            if list.size() > MAX_ADOPTED_BYTES {
                list.projects.pop();
                list.complete = false;
            }
        }
        list
    }

    /// The check of the hub: a list that fails it is `400 MALFORMED`.
    #[must_use]
    pub fn sound(&self) -> bool {
        let repeated = self.projects.iter().enumerate().any(|(at, one)| {
            self.projects[..at]
                .iter()
                .any(|other| other.name == one.name)
        });
        self.projects.len() <= MAX_ADOPTED_PROJECTS
            && !repeated
            && self.projects.iter().all(AdoptedProject::reportable)
    }

    /// The bytes of the member as UTF-8 JSON.
    #[must_use]
    pub fn size(&self) -> usize {
        serde_json::to_vec(self).map_or(usize::MAX, |bytes| bytes.len())
    }

    /// The project of this name, when the list holds it.
    #[must_use]
    pub fn project(&self, name: &str) -> Option<&AdoptedProject> {
        self.projects.iter().find(|project| project.name == name)
    }
}

impl AdoptedProject {
    /// A Compose project name that is not of Anima, and paths that the hub accepts.
    #[must_use]
    pub fn reportable(&self) -> bool {
        is_project_name(&self.name)
            && !self.name.starts_with("anima-")
            && is_path(&self.folder)
            && (1..=MAX_ADOPTED_FILES).contains(&self.files.len())
            && self.files.iter().all(|file| is_path(file))
    }
}

fn is_project_name(text: &str) -> bool {
    let sound = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    (1..=63).contains(&text.len())
        && text.bytes().next().is_some_and(sound)
        && text
            .bytes()
            .all(|byte| sound(byte) || b"-_".contains(&byte))
}

fn is_path(text: &str) -> bool {
    text.starts_with('/') && text.len() <= MAX_ADOPTED_PATH_BYTES && !text.chars().any(hidden)
}

/// The Unicode classes Cc, Cf, Zl and Zp: text that a reader does not see as it is.
fn hidden(character: char) -> bool {
    const FORMAT: &[(u32, u32)] = &[
        (0xAD, 0xAD),
        (0x600, 0x605),
        (0x61C, 0x61C),
        (0x6DD, 0x6DD),
        (0x70F, 0x70F),
        (0x890, 0x891),
        (0x8E2, 0x8E2),
        (0x180E, 0x180E),
        (0x200B, 0x200F),
        (0x2028, 0x202E),
        (0x2060, 0x2064),
        (0x2066, 0x206F),
        (0xFEFF, 0xFEFF),
        (0xFFF9, 0xFFFB),
        (0x110BD, 0x110BD),
        (0x110CD, 0x110CD),
        (0x13430, 0x1343F),
        (0x1BCA0, 0x1BCA3),
        (0x1D173, 0x1D17A),
        (0xE0001, 0xE0001),
        (0xE0020, 0xE007F),
    ];
    let code = u32::from(character);
    character.is_control()
        || FORMAT
            .iter()
            .any(|&(low, high)| (low..=high).contains(&code))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(name: &str, folder: &str) -> AdoptedProject {
        AdoptedProject {
            name: name.to_owned(),
            folder: folder.to_owned(),
            files: vec![format!("{folder}/compose.yaml")],
        }
    }

    #[test]
    fn the_program_sends_only_what_the_hub_accepts_and_says_when_it_left_one_out() {
        let list = AdoptedList::of([
            project("tracks", "/srv/tracks"),
            project("anima-db", "/srv/db"),
            project("notes", "/srv/no\u{202E}tes"),
            project(&"a".repeat(64), "/srv/long"),
        ]);
        assert!(!list.complete);
        assert_eq!(list.projects, vec![project("tracks", "/srv/tracks")]);
        assert!(list.sound());

        let whole = AdoptedList::of([project("b", "/srv/b"), project("a", "/srv/a")]);
        assert!(whole.complete);
        assert_eq!(whole.projects[0].name, "a");
    }

    #[test]
    fn the_program_stops_at_the_size_of_the_member() {
        let long = format!("/{}", "x".repeat(1000));
        let numbered = |at: usize| AdoptedProject {
            name: format!("p{at:03}"),
            folder: long.clone(),
            files: vec![long.clone(); 2],
        };
        let list = AdoptedList::of((0..100).map(numbered));
        assert!(!list.complete);
        assert!(list.size() <= MAX_ADOPTED_BYTES);
        assert_eq!(list.projects[0].name, "p000");
        let mut more = list.clone();
        more.projects.push(numbered(list.projects.len()));
        assert!(
            more.size() > MAX_ADOPTED_BYTES,
            "it keeps each project that fits"
        );
    }

    #[test]
    fn the_hub_refuses_a_repeated_name_a_relative_path_and_a_format_character() {
        let refused = |projects: Vec<AdoptedProject>| {
            !AdoptedList {
                complete: true,
                projects,
            }
            .sound()
        };
        assert!(refused(vec![
            project("a", "/srv/a"),
            project("a", "/srv/b")
        ]));
        assert!(refused(vec![project("a", "srv/a")]));
        assert!(refused(vec![project("a", "/srv/\u{200B}a")]));
        assert!(refused(vec![AdoptedProject {
            files: Vec::new(),
            ..project("a", "/srv/a")
        }]));
        assert!(!refused(vec![project("a", "/srv/ä")]));
    }
}
