//! The synthetic engine of the H182 model: named volumes and the containers that mount them by
//! name. Its rules are the Docker facts D1 to D3 and D5 of Section 3 of the review record, from
//! the Docker documentation and the H175 record; D4 is assumed (Section 12). They are not tried
//! on Docker (T5 of the record).

use std::collections::{BTreeMap, BTreeSet};

use anima_applications::{Command, Container, Inventory, Plan, Step, Volume};

/// One volume as the engine reports it at one moment. Docker gives a volume no identifier but
/// its name (D4): the creation time and the labels are the other facts that a read can compare.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Identity {
    pub(crate) name: String,
    /// `CreatedAt`, as a tick of the clock of the model.
    pub(crate) created: u64,
    /// The label `com.docker.compose.project`.
    pub(crate) project: Option<String>,
    /// The proposed creation mark (P1), a label that the engine never changes after the creation.
    pub(crate) mark: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mounting {
    pub(crate) name: String,
    /// The label `com.docker.compose.project`.
    pub(crate) project: Option<String>,
    pub(crate) running: bool,
    /// The names of the volumes that the container mounts.
    pub(crate) mounts: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    InUse,
    Absent,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Engine {
    volumes: BTreeMap<String, Identity>,
    containers: BTreeMap<String, Mounting>,
    /// Each container that the engine started, in order. A later removal does not erase it.
    started: Vec<String>,
    clock: u64,
}

impl Engine {
    /// D1: a create of a name that exists returns that volume and changes nothing.
    pub(crate) fn volume_create(
        &mut self,
        name: &str,
        (project, mark): (Option<&str>, Option<&str>),
    ) -> Identity {
        if let Some(found) = self.volumes.get(name) {
            return found.clone();
        }
        self.clock += 1;
        let made = Identity {
            name: name.to_owned(),
            created: self.clock,
            project: project.map(str::to_owned),
            mark: mark.map(str::to_owned),
        };
        self.volumes.insert(name.to_owned(), made.clone());
        made
    }

    /// D2: the engine refuses to remove a volume that a container mounts, running or not.
    pub(crate) fn volume_rm(&mut self, name: &str) -> Result<(), Refused> {
        if !self.mounters(name).is_empty() {
            return Err(Refused::InUse);
        }
        self.volumes.remove(name).map(|_| ()).ok_or(Refused::Absent)
    }

    /// A different program removes the volume and makes it again under the same name and
    /// project label, with `mark` (a copy of the old mark, or none).
    pub(crate) fn replace(&mut self, name: &str, mark: Option<&str>) {
        let project = self
            .volumes
            .get(name)
            .and_then(|found| found.project.clone());
        self.volume_rm(name).expect("no container mounts it");
        self.volume_create(name, (project.as_deref(), mark));
    }

    pub(crate) fn container_create(
        &mut self,
        id: &str,
        (name, project): (&str, &str),
        mounts: &[&str],
    ) {
        let mounting = Mounting {
            name: name.to_owned(),
            project: Some(project.to_owned()),
            running: false,
            mounts: mounts.iter().map(|&mount| mount.to_owned()).collect(),
        };
        self.containers.insert(id.to_owned(), mounting);
    }

    pub(crate) fn container_rm(&mut self, id: &str) {
        self.containers.remove(id);
    }

    pub(crate) fn start(&mut self, project: &str) {
        for (id, container) in &mut self.containers {
            if container.project.as_deref() == Some(project) {
                container.running = true;
                self.started.push(id.clone());
            }
        }
    }

    /// The containers that the engine started, also those that were removed after the start.
    pub(crate) fn started(&self) -> &[String] {
        &self.started
    }

    pub(crate) fn identity(&self, name: &str) -> Option<&Identity> {
        self.volumes.get(name)
    }

    pub(crate) fn containers(&self) -> impl Iterator<Item = &Mounting> {
        self.containers.values()
    }

    /// The volumes with the project label of `project`, as a label filter reads them.
    pub(crate) fn of_the_project(&self, project: &str) -> BTreeSet<Identity> {
        self.volumes
            .values()
            .filter(|volume| volume.project.as_deref() == Some(project))
            .cloned()
            .collect()
    }

    pub(crate) fn mounters(&self, name: &str) -> Vec<&Mounting> {
        self.containers
            .values()
            .filter(|container| container.mounts.iter().any(|mount| mount == name))
            .collect()
    }

    /// What the applications program reads: names and project labels only (`Inventory`).
    pub(crate) fn inventory(&self) -> Inventory {
        let containers = self.containers.iter().map(|(id, container)| Container {
            id: id.clone(),
            name: container.name.clone(),
            project: container.project.clone(),
            folder: None,
            running: container.running,
            restarts: false,
        });
        let volumes = self.volumes.values().map(|volume| Volume {
            name: volume.name.clone(),
            project: volume.project.clone(),
        });
        Inventory {
            containers: containers.collect(),
            volumes: volumes.collect(),
            ..Inventory::default()
        }
    }

    /// Runs the Docker commands of a real plan in their order. A step that fails stops the plan,
    /// as the executor of the program does (`Step`). False when a step failed.
    pub(crate) fn run(&mut self, plan: &Plan) -> bool {
        plan.steps.iter().all(|step| match step {
            Step::Run(command) => self.command(command),
            _ => true,
        })
    }

    /// D3: `docker volume rm` with more than one name removes each that it can, and fails when
    /// it could not remove one.
    fn command(&mut self, command: &Command) -> bool {
        let (verbs, operands) = super::verbs_and_operands(&command.arguments);
        match verbs.as_slice() {
            ["container", "rm", "--force"] => {
                for id in operands {
                    self.container_rm(id);
                }
                true
            }
            ["volume", "rm"] => {
                let mut each_removed = true;
                for name in operands {
                    each_removed &= self.volume_rm(name).is_ok();
                }
                each_removed
            }
            other => panic!("the model does not run {other:?}"),
        }
    }
}
