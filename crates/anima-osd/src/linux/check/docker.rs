use super::{Failure, Finding, UnitState, output, unit};

/// More starts than this one after the other mean a fault, not a slow start.
const RESTARTS: u32 = 3;

/// Ask the engine one fixed question through its local socket. Only a running engine is asked:
/// systemd holds the socket and would start a stopped engine for the question.
pub async fn ask(question: &[&str]) -> Result<String, Failure> {
    if unit("docker.service").await != UnitState::Active {
        return Err(Failure::NotStarted);
    }
    let engine = [
        "--config",
        "/etc/anima/docker-client",
        "--host",
        "unix:///run/docker.sock",
    ];
    output("docker", &[&engine, question].concat()).await
}

/// How often systemd started the unit again by itself since its last start on request.
async fn restarts(name: &str) -> u32 {
    output(
        "systemctl",
        &["show", "--property=NRestarts", "--value", "--", name],
    )
    .await
    .ok()
    .and_then(|text| text.trim().parse().ok())
    .unwrap_or(0)
}

/// The services that decide whether Docker works, and what the engine says of its containers.
struct Engine {
    service: UnitState,
    runtime: UnitState,
    protection: UnitState,
    /// The reader that gives the hub its container list for the Docker check of the device page.
    inventory: UnitState,
    /// The higher restart count of Docker and the container service below it.
    restarts: u32,
    containers: Result<Containers, Failure>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Containers {
    running: usize,
    stopped: usize,
    unhealthy: usize,
    restarting: usize,
    dead: usize,
}

pub async fn check() -> Finding {
    let list = ["ps", "--all", "--format", "{{.State}}\t{{.Status}}"];
    let (service, runtime, protection, inventory, engine, below, answer) = tokio::join!(
        unit("docker.service"),
        unit("containerd.service"),
        unit("anima-workspace-network.service"),
        unit("anima-inventory-containers.socket"),
        restarts("docker.service"),
        restarts("containerd.service"),
        ask(&list),
    );
    judge(&Engine {
        service,
        runtime,
        protection,
        inventory,
        restarts: engine.max(below),
        containers: answer.and_then(|text| count(&text).ok_or(Failure::Unreadable)),
    })
}

fn count(list: &str) -> Option<Containers> {
    let mut containers = Containers::default();
    for line in list.lines() {
        let (state, status) = line.split_once('\t')?;
        let group = match state {
            "running" if status.contains("(unhealthy)") => &mut containers.unhealthy,
            "running" => &mut containers.running,
            "restarting" => &mut containers.restarting,
            "dead" => &mut containers.dead,
            "exited" | "created" | "paused" | "removing" => &mut containers.stopped,
            _ => return None,
        };
        *group += 1;
    }
    Some(containers)
}

fn judge(engine: &Engine) -> Finding {
    match engine.containers {
        Ok(containers) => working(containers, engine.inventory),
        Err(failure) => broken(engine, failure),
    }
}

fn working(containers: Containers, inventory: UnitState) -> Finding {
    let faults: Vec<_> = [
        (containers.unhealthy, "unhealthy"),
        (containers.restarting, "restarting again and again"),
        (containers.dead, "dead"),
    ]
    .into_iter()
    .filter(|(number, _)| *number > 0)
    .map(|(number, fault)| format!("{number} {fault}"))
    .collect();
    if !faults.is_empty() {
        return Finding::problem(format!(
            "Docker runs, but some containers have a fault: {}. Open Workloads and read the log of each one.",
            faults.join(", ")
        ));
    }
    let Containers {
        running, stopped, ..
    } = containers;
    match inventory {
        UnitState::Active => Finding::ok(format!(
            "Docker runs. Containers: {running} running, {stopped} stopped."
        )),
        UnitState::Unknown | UnitState::Activating => Finding::unchecked(
            "Docker runs, but the reader that shows its containers in Anima could not be checked.",
        ),
        _ => Finding::problem(
            "Docker runs, but Anima cannot read its containers, so the Docker check on the device page fails. Restart this computer.",
        ),
    }
}

fn broken(engine: &Engine, failure: Failure) -> Finding {
    let Engine {
        service,
        runtime,
        protection,
        ..
    } = engine;
    if *protection == UnitState::Failed {
        Finding::problem(
            "Docker cannot start, because the network protection for agents did not load. Restart this computer; if this returns, go back to the previous version in Updates.",
        )
    } else if engine.restarts > RESTARTS && [*service, *runtime].contains(&UnitState::Activating) {
        Finding::problem(
            "Docker stops with an error each time it starts, so no application or agent runs. Look at Disk here, then restart this computer.",
        )
    } else if [*service, *runtime].contains(&UnitState::Activating) {
        Finding::unchecked("Docker is still starting. Check again in a minute.")
    } else if *runtime == UnitState::Failed {
        Finding::problem(
            "Docker cannot start, because the container service below it stopped with an error. Look at Disk here, then restart this computer.",
        )
    } else if *service == UnitState::Failed {
        Finding::problem(
            "Docker stopped with an error, so no application or agent runs. Look at Disk here, then restart this computer.",
        )
    } else if matches!(service, UnitState::Inactive | UnitState::Deactivating) {
        Finding::problem(
            "Docker is not running, so no application or agent runs. Restart this computer.",
        )
    } else if *service == UnitState::Active
        && matches!(failure, Failure::TimedOut | Failure::Refused)
    {
        Finding::problem(
            "Docker is on but does not answer. Wait a minute and check again; if this returns, restart this computer.",
        )
    } else {
        Finding::unchecked("The state of Docker could not be read.")
    }
}

#[cfg(test)]
mod tests {
    use super::{super::State, Containers, Engine, Failure, UnitState, count, judge};

    fn healthy() -> Engine {
        Engine {
            service: UnitState::Active,
            runtime: UnitState::Active,
            protection: UnitState::Active,
            inventory: UnitState::Active,
            restarts: 0,
            containers: Ok(Containers {
                running: 3,
                stopped: 1,
                ..Containers::default()
            }),
        }
    }

    /// An engine that gives no answer while `docker.service` is in `service`.
    fn silent(service: UnitState) -> Engine {
        Engine {
            service,
            containers: Err(Failure::Refused),
            ..healthy()
        }
    }

    #[test]
    fn a_working_engine_is_ok_and_names_the_stopped_containers() {
        let finding = judge(&healthy());
        assert_eq!(finding.state, State::Ok);
        assert_eq!(
            finding.reason,
            "Docker runs. Containers: 3 running, 1 stopped."
        );
    }

    #[test]
    fn each_cause_of_a_broken_engine_has_its_own_words() {
        let protection = Engine {
            protection: UnitState::Failed,
            ..silent(UnitState::Inactive)
        };
        let runtime = Engine {
            runtime: UnitState::Failed,
            ..silent(UnitState::Inactive)
        };
        let looping = Engine {
            restarts: 9,
            runtime: UnitState::Activating,
            ..silent(UnitState::Inactive)
        };
        for (engine, words) in [
            (protection, "network protection"),
            (runtime, "container service below it"),
            (looping, "each time it starts"),
            (silent(UnitState::Failed), "stopped with an error"),
            (silent(UnitState::Inactive), "is not running"),
            (silent(UnitState::Active), "does not answer"),
        ] {
            let finding = judge(&engine);
            assert_eq!(finding.state, State::Problem);
            assert!(finding.reason.contains(words), "{}", finding.reason);
        }
    }

    #[test]
    fn a_faulty_container_or_a_closed_reader_is_a_problem_of_a_running_engine() {
        let listed = count(
            "running\tUp 2 hours (unhealthy)\nrestarting\tRestarting (1)\nexited\tExited (0)\n",
        );
        let faulty = judge(&Engine {
            containers: listed.ok_or(Failure::Unreadable),
            ..healthy()
        });
        assert_eq!(faulty.state, State::Problem);
        assert!(
            faulty.reason.contains("1 unhealthy, 1 restarting"),
            "{}",
            faulty.reason
        );
        let closed = judge(&Engine {
            inventory: UnitState::Failed,
            ..healthy()
        });
        assert_eq!(closed.state, State::Problem);
        assert!(closed.reason.contains("device page"), "{}", closed.reason);
    }

    #[test]
    fn an_unread_engine_is_never_ok() {
        let unreadable = Engine {
            containers: Err(Failure::Unreadable),
            ..healthy()
        };
        let no_client = Engine {
            containers: Err(Failure::NotStarted),
            ..healthy()
        };
        let reader = Engine {
            inventory: UnitState::Unknown,
            ..healthy()
        };
        for engine in [
            silent(UnitState::Unknown),
            silent(UnitState::Activating),
            unreadable,
            no_client,
            reader,
        ] {
            assert_eq!(judge(&engine).state, State::CouldNotCheck);
        }
    }

    #[test]
    fn a_list_in_an_unknown_form_is_not_counted() {
        assert_eq!(count(""), Some(Containers::default()));
        assert_eq!(count("running"), None);
        assert_eq!(count("unheard-of\tUp"), None);
    }
}
