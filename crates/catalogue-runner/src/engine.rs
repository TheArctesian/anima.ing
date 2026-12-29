//! The container engine of the machine, through its command line.

mod command;
mod observed;

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

pub(crate) use observed::{Container, VolumeSize};

use crate::stop::Until;

const PROJECT_LABEL: &str = "com.docker.compose.project";
/// Fixed, so that no variable or context of the caller sends the test to a different machine.
const SOCKET: &str = "unix:///var/run/docker.sock";
const ANSWER: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Fault {
    #[error("a signal ended the test")]
    Stopped,
    #[error("the command reached its time limit")]
    Late,
    #[error("the command failed")]
    Refused,
    #[error("the engine did not start or gave an answer that cannot be read")]
    Unusable,
}

/// What the engine holds other than images. A pulled image changes no test.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Held {
    pub containers: Vec<String>,
    pub volumes: Vec<String>,
    pub networks: Vec<String>,
}

impl Held {
    pub(crate) const fn is_empty(&self) -> bool {
        self.containers.is_empty() && self.volumes.is_empty() && self.networks.is_empty()
    }
}

/// The one project of a test.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Project<'a> {
    pub name: &'a str,
    pub folder: &'a Path,
    pub file: &'a Path,
}

#[derive(Clone, Debug)]
pub struct Engine {
    program: PathBuf,
    /// An empty configuration, so that no sign-in of the caller is used.
    configuration: PathBuf,
}

impl Engine {
    #[must_use]
    pub const fn new(program: PathBuf, configuration: PathBuf) -> Self {
        Self {
            program,
            configuration,
        }
    }

    fn run(&self, arguments: &[&str], until: &Until<'_>) -> Result<String, Fault> {
        let configuration = self.configuration.to_str().ok_or(Fault::Unusable)?;
        let mut all = vec!["--host", SOCKET, "--config", configuration];
        all.extend(arguments);
        command::run(&self.program, &all, until)
    }

    /// One question, which a slow test does not hold for longer than [`ANSWER`].
    fn ask(&self, arguments: &[&str], until: &Until<'_>) -> Result<String, Fault> {
        self.run(arguments, &Until::after(ANSWER, until.stop))
    }

    fn names(&self, arguments: &[&str], until: &Until<'_>) -> Result<Vec<String>, Fault> {
        let answer = self.ask(arguments, until)?;
        Ok(answer.lines().map(str::to_owned).collect())
    }

    /// What the engine holds: all of it, or only what belongs to `project`.
    pub(crate) fn held(&self, project: Option<&str>, until: &Until<'_>) -> Result<Held, Fault> {
        let label = project.map(|project| format!("label={PROJECT_LABEL}={project}"));
        let filtered = |verbs: &[&'static str]| {
            let mut arguments: Vec<&str> = verbs.to_vec();
            if let Some(label) = label.as_deref() {
                arguments.extend(["--filter", label]);
            }
            self.names(&arguments, until)
        };
        Ok(Held {
            containers: filtered(&["container", "ls", "--all", "--quiet", "--no-trunc"])?,
            volumes: filtered(&["volume", "ls", "--quiet"])?,
            networks: filtered(&["network", "ls", "--quiet", "--filter", "type=custom"])?,
        })
    }

    pub(crate) fn pull(&self, image: &str, until: &Until<'_>) -> Result<(), Fault> {
        self.run(&["image", "pull", "--quiet", "--", image], until)
            .map(drop)
    }

    pub(crate) fn image_bytes(&self, image: &str, until: &Until<'_>) -> Result<u64, Fault> {
        let answer = self.ask(
            &["image", "inspect", "--format", "{{.Size}}", "--", image],
            until,
        )?;
        answer.trim().parse().map_err(|_| Fault::Unusable)
    }

    fn compose(
        &self,
        project: &Project<'_>,
        verbs: &[&str],
        until: &Until<'_>,
    ) -> Result<(), Fault> {
        let folder = project.folder.to_str().ok_or(Fault::Unusable)?;
        let file = project.file.to_str().ok_or(Fault::Unusable)?;
        let mut arguments = vec![
            "compose",
            "--project-name",
            project.name,
            "--project-directory",
            folder,
            "--file",
            file,
        ];
        arguments.extend(verbs);
        self.run(&arguments, until).map(drop)
    }

    /// The verbs of the applications program (`work/apply/version.rs`). `again` makes each
    /// container new, so that only what a volume holds is still there.
    pub(crate) fn start(
        &self,
        project: &Project<'_>,
        again: bool,
        until: &Until<'_>,
    ) -> Result<(), Fault> {
        let mut verbs = vec![
            "up",
            "-d",
            "--remove-orphans",
            "--pull",
            "never",
            "--no-build",
        ];
        if again {
            verbs.push("--force-recreate");
        }
        self.compose(project, &verbs, until)
    }

    pub(crate) fn remove(&self, project: &Project<'_>, until: &Until<'_>) -> Result<(), Fault> {
        self.compose(project, &["down", "--volumes", "--remove-orphans"], until)
    }

    /// Removes `held` by name. Give it only what [`Engine::held`] found for one project.
    pub(crate) fn force_remove(&self, held: &Held, until: &Until<'_>) {
        let groups: [(&[&str], &[String]); 3] = [
            (
                &["container", "rm", "--force", "--volumes", "--"],
                &held.containers,
            ),
            (&["network", "rm", "--"], &held.networks),
            (&["volume", "rm", "--"], &held.volumes),
        ];
        for (verbs, names) in groups {
            if !names.is_empty() {
                let mut arguments = verbs.to_vec();
                arguments.extend(names.iter().map(String::as_str));
                // The caller asks again what is held, which shows a removal that failed.
                let _ = self.ask(&arguments, until);
            }
        }
    }

    /// Deletes the folder `inside` of the folder of `project` as root, with the `rm` of
    /// `image`: a container can own files there that the user of the runner cannot delete. The
    /// container sees only that one folder, so a link leads to nothing outside it.
    pub(crate) fn delete_as_root(
        &self,
        project: &Project<'_>,
        (inside, image): (&str, &str),
        until: &Until<'_>,
    ) -> Result<(), Fault> {
        let folder = project.folder.to_str().ok_or(Fault::Unusable)?;
        let label = format!("{PROJECT_LABEL}={}", project.name);
        let mount = format!("type=bind,source={folder},target=/anima-test");
        let path = format!("/anima-test/{inside}");
        let arguments = [
            "container",
            "run",
            "--rm",
            "--pull",
            "never",
            "--network",
            "none",
            "--user",
            "0:0",
            "--label",
            &label,
            "--mount",
            &mount,
            "--entrypoint",
            "rm",
            image,
            "-rf",
            "--",
            &path,
        ];
        self.ask(&arguments, until).map(drop)
    }

    pub(crate) fn containers(
        &self,
        project: &str,
        until: &Until<'_>,
    ) -> Result<Vec<Container>, Fault> {
        let identifiers = self.held(Some(project), until)?.containers;
        if identifiers.is_empty() {
            return Ok(Vec::new());
        }
        let mut arguments = vec!["container", "inspect", "--"];
        arguments.extend(identifiers.iter().map(String::as_str));
        observed::read(&self.ask(&arguments, until)?)
    }

    pub(crate) fn copy(&self, from: &str, to: &str, until: &Until<'_>) -> Result<(), Fault> {
        self.ask(&["container", "cp", "--quiet", "--", from, to], until)
            .map(drop)
    }

    pub(crate) fn volume_sizes(&self, until: &Until<'_>) -> Result<Vec<VolumeSize>, Fault> {
        let answer = self.ask(
            &["system", "df", "--verbose", "--format", "{{json .Volumes}}"],
            until,
        )?;
        observed::volume_sizes(&answer)
    }
}
