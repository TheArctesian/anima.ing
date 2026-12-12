use super::*;

const APPLICATION: &str = "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e";
const IMAGE: &str = "sha256:f59abe656b692d901e184be3445e084786602108599d2a51d229c0f5a48c71bf";
const ADMISSION: [u8; 16] = [1; 16];
const ATTEMPT: [u8; 16] = [2; 16];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Change {
    #[default]
    None,
    Collision,
    Generation,
    Mount,
    WrongPort,
    WrongAddress,
    AlreadyRunning,
    UnknownCreate,
    UnknownInspect,
    UnknownStart,
}

#[derive(Default)]
struct Engine {
    change: Change,
    observed_count: usize,
    trace: Vec<&'static str>,
    started_ids: Vec<String>,
}

fn generation() -> Generation {
    Generation {
        engine: "engine-before-check".to_owned(),
        policy: "exact-local-profile".to_owned(),
    }
}

fn created() -> Created {
    Created {
        network_id: "exact-network-id".to_owned(),
        containers: vec!["exact-container-id".to_owned()],
    }
}

impl DisposableProvider for Engine {
    fn observe(&mut self, _: &Target, _: Instant) -> Result<Inventory, Refusal> {
        self.trace.push("observe");
        self.observed_count += 1;
        let changed = self.observed_count > 1;
        let mut generation = generation();
        if changed && self.change == Change::Generation {
            generation.policy = "changed-policy".to_owned();
        }
        Ok(Inventory {
            generation,
            profile_verified: true,
            managed: true,
            complete: true,
            project_absent: true,
            conflicting_ports: if changed && self.change == Change::Collision {
                BTreeSet::from([41001])
            } else {
                BTreeSet::new()
            },
        })
    }

    fn record(&mut self, _: &Approved, attempt: [u8; 16]) -> Result<(), Refusal> {
        assert_eq!(attempt, ATTEMPT);
        self.trace.push("record");
        Ok(())
    }

    fn create_only(
        &mut self,
        _: &Approved,
        attempt: [u8; 16],
        _: Instant,
    ) -> Result<Created, Refusal> {
        assert_eq!(attempt, ATTEMPT);
        self.trace.push("create-only");
        if self.change == Change::UnknownCreate {
            Err(Refusal::OutcomeUnconfirmed)
        } else {
            Ok(created())
        }
    }

    fn inspect(&mut self, ids: &Created, _: Instant) -> Result<Inspected, Refusal> {
        self.trace.push("inspect-all");
        assert_eq!(ids, &created());
        if self.change == Change::UnknownInspect {
            return Err(Refusal::OutcomeUnconfirmed);
        }
        let mut ports = target().ports;
        if self.change == Change::WrongPort {
            ports[0].published = 8080;
        }
        if self.change == Change::WrongAddress {
            ports[0].address = Ipv4Addr::UNSPECIFIED;
        }
        Ok(Inspected {
            ids: ids.clone(),
            generation: generation(),
            attempt: ATTEMPT,
            application: APPLICATION.to_owned(),
            volumes_absent: self.change != Change::Mount,
            never_started: self.change != Change::AlreadyRunning,
            network_verified: true,
            images: images(),
            complete_ports: ports,
        })
    }

    fn start_exact(&mut self, verified: &Inspected, _: Instant) -> Result<(), Refusal> {
        self.trace.push("start-by-id");
        if self.change == Change::UnknownStart {
            return Err(Refusal::OutcomeUnconfirmed);
        }
        self.started_ids = verified.ids.containers.clone();
        Ok(())
    }
}

fn target() -> Target {
    Target {
        request: "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d99".to_owned(),
        revision: 1,
        application: APPLICATION.to_owned(),
        device: "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d98".to_owned(),
        plan_digest: [12; 32],
        ports: vec![Port {
            service: "relay".to_owned(),
            target: 8080,
            published: 41001,
            address: Ipv4Addr::LOCALHOST,
            transport: Transport::Tcp,
        }],
    }
}

fn images() -> Vec<Image> {
    vec![Image {
        service: "relay".to_owned(),
        digest: IMAGE.to_owned(),
    }]
}

fn compose() -> String {
    format!(
        "services:\n  relay:\n    image: example/relay@{IMAGE}\n    environment:\n      DEBUG: ${{CARD_DEBUG}}\n    ports:\n      - target: 8080\n        published: 41001\n        host_ip: 127.0.0.1\n        protocol: tcp\n"
    )
}

fn approved(compose: &str, environment: &[u8]) -> Approved {
    Approved {
        target: target(),
        admission_id: ADMISSION,
        compose_sha256: hash(compose.as_bytes()),
        environment_sha256: Some(hash(environment)),
        images: images(),
    }
}

#[test]
fn h75_disposable_launch_checks_the_final_file_and_starts_exactly_once() {
    let mut proof = Admission::default();
    let mut engine = Engine::default();
    let compose = compose();
    let env = b"CARD_DEBUG=true\n";
    let approval = approved(&compose, env);
    let started = Instant::now();
    proof
        .check(&mut engine, target(), ADMISSION, started)
        .unwrap();
    let lease = started + Duration::from_secs(90);
    proof
        .apply(
            &mut engine,
            &approval,
            (compose.as_bytes(), Some(env)),
            (ATTEMPT, lease),
        )
        .unwrap();
    assert_eq!(
        engine.trace,
        [
            "observe",
            "observe",
            "record",
            "create-only",
            "inspect-all",
            "start-by-id"
        ]
    );
    assert_eq!(engine.started_ids, created().containers);
    let retry = proof.apply(
        &mut engine,
        &approval,
        (compose.as_bytes(), Some(env)),
        (ATTEMPT, lease),
    );
    assert_eq!(retry, Err(Refusal::CheckExpired));
    assert_eq!(engine.trace.len(), 6);
}

#[test]
fn h75_disposable_launch_does_not_start_on_unconfirmed_identity_or_retry_ambiguous_effects() {
    let compose = compose();
    let env = b"CARD_DEBUG=true\n";
    let approval = approved(&compose, env);
    for (change, refusal, last) in [
        (Change::Collision, Refusal::HostPortInUse, "observe"),
        (Change::Generation, Refusal::PolicyChanged, "observe"),
        (Change::Mount, Refusal::OutcomeUnconfirmed, "inspect-all"),
        (
            Change::WrongPort,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (
            Change::WrongAddress,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (
            Change::AlreadyRunning,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (
            Change::UnknownCreate,
            Refusal::OutcomeUnconfirmed,
            "create-only",
        ),
        (
            Change::UnknownInspect,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (
            Change::UnknownStart,
            Refusal::OutcomeUnconfirmed,
            "start-by-id",
        ),
    ] {
        let mut proof = Admission::default();
        let mut engine = Engine {
            change,
            ..Engine::default()
        };
        let started = Instant::now();
        proof
            .check(&mut engine, target(), ADMISSION, started)
            .unwrap();
        let lease = started + Duration::from_secs(90);
        let result = proof.apply(
            &mut engine,
            &approval,
            (compose.as_bytes(), Some(env)),
            (ATTEMPT, lease),
        );
        assert_eq!(result, Err(refusal), "{change:?}");
        assert_eq!(engine.trace.last(), Some(&last), "{change:?}");
        assert!(engine.started_ids.is_empty());
        if last != "observe" {
            let steps = engine.trace.len();
            let retry = proof.apply(
                &mut engine,
                &approval,
                (compose.as_bytes(), Some(env)),
                (ATTEMPT, lease),
            );
            assert_eq!(retry, Err(Refusal::CheckExpired));
            assert_eq!(engine.trace.len(), steps);
        }
    }
}

#[test]
fn h75_disposable_recheck_refuses_changed_files_and_stale_probe() {
    let mut proof = Admission::default();
    let mut engine = Engine::default();
    let start = Instant::now();
    let compose = compose();
    let env = b"CARD_DEBUG=true\n";
    let approval = approved(&compose, env);
    proof
        .check(&mut engine, target(), ADMISSION, start)
        .unwrap();
    assert_eq!(
        proof.apply(
            &mut engine,
            &approval,
            (compose.as_bytes(), Some(b"CARD_DEBUG=false\n")),
            (ATTEMPT, start + WINDOW)
        ),
        Err(Refusal::FileMismatch)
    );
    proof.proof.as_mut().unwrap().expires = start;
    assert_eq!(
        proof.apply(
            &mut engine,
            &approval,
            (compose.as_bytes(), Some(env)),
            (ATTEMPT, start + WINDOW)
        ),
        Err(Refusal::CheckExpired)
    );
    assert_eq!(engine.trace, ["observe"]);
}
