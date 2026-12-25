//! Copies of the hosting files that only root can write. Root makes them with its first command
//! and checks them by the SHA-256 that this program read before the question, so that no other
//! program of the user changes what root installs, also when the commands take an hour.

use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

use super::root_shell::{SHELL, quoted};
use super::step::Step;

const INSTALL: &str = "/usr/bin/install";

/// Where root keeps the copies on one system, and the commands of that system.
#[derive(Debug)]
pub struct Stage {
    /// Below a folder that only root can write.
    pub folder: &'static str,
    pub group: &'static str,
    /// The command that checks `<SHA-256>  <file>` lines from its standard input.
    pub check: &'static str,
}

pub const LINUX: Stage = Stage {
    folder: "/var/lib/anima-hosting-setup",
    group: "root",
    check: "/usr/bin/sha256sum -c --status",
};

pub const MAC: Stage = Stage {
    folder: "/Library/PrivilegedHelperTools/ing.anima.hosting-setup",
    group: "wheel",
    check: "/usr/bin/shasum -a 256 -c -s",
};

/// One file that root copies, as it was before the question.
#[derive(Debug)]
pub struct Source {
    pub name: &'static str,
    pub path: PathBuf,
    pub sha256: String,
}

impl Source {
    /// # Errors
    /// The I/O error when `path` cannot be read.
    pub fn read(name: &'static str, path: &Path) -> io::Result<Self> {
        Ok(Self {
            name,
            path: path.to_owned(),
            sha256: sha256_of(path)?,
        })
    }

    /// Whether the file at `installed` is not this one. A file that this user cannot read counts
    /// as the same, so that nothing asks for a password at each run.
    #[must_use]
    pub fn differs_from(&self, installed: &Path) -> bool {
        match sha256_of(installed) {
            Ok(sha256) => sha256 != self.sha256,
            Err(error) => error.kind() == io::ErrorKind::NotFound,
        }
    }
}

fn sha256_of(path: &Path) -> io::Result<String> {
    use std::fmt::Write as _;
    let digest = Sha256::digest(std::fs::read(path)?);
    Ok(digest.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    }))
}

impl Stage {
    /// The path of the copy with the name `name`.
    #[must_use]
    pub fn path(&self, name: &str) -> String {
        format!("{}/{name}", self.folder)
    }

    /// The commands that copy `sources` and check the copies.
    #[must_use]
    pub fn steps(&self, sources: &[Source]) -> Vec<Step> {
        let owned = ["-o", "root", "-g", self.group, "-m"];
        let mut folder = Step::new(INSTALL, &["-d"]);
        folder.args.extend(owned.map(str::to_owned));
        folder
            .args
            .extend(["0700".to_owned(), self.folder.to_owned()]);
        let mut steps = vec![self.clean_step(), folder];
        let mut sums = String::new();
        for source in sources {
            let mut copy = Step::new(INSTALL, &owned);
            copy.args.extend([
                "0600".to_owned(),
                source.path.to_string_lossy().into_owned(),
                self.path(source.name),
            ]);
            steps.push(copy);
            sums.push(' ');
            sums.push_str(&quoted(&format!("{}  {}", source.sha256, source.name)));
        }
        let check = format!(
            "cd {} && printf '%s\\n'{sums} | {}",
            self.folder, self.check
        );
        steps.push(Step::new(SHELL, &["-c", &check]));
        steps
    }

    /// The command that removes the copies.
    #[must_use]
    pub fn clean_step(&self) -> Step {
        let mut remove = Step::new("/bin/rm", &["-rf", self.folder]);
        remove.may_fail = true;
        remove
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use super::*;
    use crate::units::step::{STEP_DEADLINE, run_step};

    #[cfg(target_os = "linux")]
    const HERE: Stage = LINUX;
    #[cfg(target_os = "macos")]
    const HERE: Stage = MAC;

    #[test]
    fn h32_a_copy_that_is_not_the_file_of_before_the_question_stops_the_setup() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("unit");
        std::fs::write(&file, "of Anima").expect("written");
        let source = Source::read("unit", &file).expect("read");
        assert!(!source.differs_from(&file));
        assert!(source.differs_from(&folder.path().join("none")));

        let steps = HERE.steps(std::slice::from_ref(&source));
        let check = steps.last().expect("the check");
        let here = |step: &Step| {
            let text = step.args[1].replace(HERE.folder, &folder.path().to_string_lossy());
            Step::new(SHELL, &["-c", &text])
        };
        assert!(run_step(&here(check), STEP_DEADLINE).expect("ran"));
        std::fs::write(&file, "of a different program").expect("written");
        assert!(!run_step(&here(check), STEP_DEADLINE).expect("ran"));
        assert!(source.differs_from(&file));
    }

    #[test]
    fn h32_the_copies_are_in_a_new_folder_that_only_root_reads() {
        let source = Source {
            name: "unit",
            path: PathBuf::from("/home/ada/unit"),
            sha256: "00".to_owned(),
        };
        let steps = LINUX.steps(&[source]);
        assert_eq!(steps[0].args, ["-rf", LINUX.folder]);
        assert_eq!(
            steps[1].args,
            ["-d", "-o", "root", "-g", "root", "-m", "0700", LINUX.folder]
        );
        assert_eq!(steps[2].args[6..], ["/home/ada/unit", &LINUX.path("unit")]);
    }
}
