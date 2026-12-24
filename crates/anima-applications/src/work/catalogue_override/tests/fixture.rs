use super::*;

const APPLICATION: &str = "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e";
const IMAGE: &str = "sha256:f59abe656b692d901e184be3445e084786602108599d2a51d229c0f5a48c71bf";
pub(super) const ADMISSION: [u8; 16] = [1; 16];
pub(super) const ATTEMPT: [u8; 16] = [2; 16];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Change {
    #[default]
    None,
    ProjectCreated,
    Collision,
    LateCollision,
    ConflictingStart,
    Generation,
    Mount,
    WrongPort,
    WrongAddress,
    AlreadyRunning,
    ContainerName,
    InvalidNetwork,
    ShortNetwork,
    ShortContainer,
    UnknownCreate,
    UnknownInspect,
    UnknownStart,
}

#[derive(Default)]
pub(super) struct Engine {
    change: Change,
    observed_count: usize,
    pub(super) trace: Vec<&'static str>,
    pub(super) started_ids: Vec<String>,
}

fn generation() -> Generation {
    Generation {
        engine: "engine-before-check".to_owned(),
        policy: "exact-local-profile".to_owned(),
    }
}

pub(super) fn created() -> Created {
    Created {
        network_id: "a".repeat(64),
        containers: vec!["b".repeat(64)],
    }
}

impl Engine {
    pub(super) fn with(change: Change) -> Self {
        Self {
            change,
            ..Self::default()
        }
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
            project_absent: !(changed && self.change == Change::ProjectCreated),
            conflicting_ports: if (changed && self.change == Change::Collision)
                || (self.observed_count > 2 && self.change == Change::LateCollision)
            {
                BTreeSet::from([41001])
            } else {
                BTreeSet::new()
            },
        })
    }

    fn record(&mut self, _: &Approved, attempt: [u8; 16], _: Instant) -> Result<(), Refusal> {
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
        let mut ids = created();
        match self.change {
            Change::UnknownCreate => return Err(Refusal::OutcomeUnconfirmed),
            Change::ContainerName => ids.containers[0] = "relay".to_owned(),
            Change::ShortContainer => ids.containers[0].truncate(12),
            Change::InvalidNetwork => ids.network_id = "g".repeat(64),
            Change::ShortNetwork => ids.network_id.truncate(12),
            _ => {}
        }
        Ok(ids)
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
            verified_network: Some(ids.network_id.clone()),
            bindings_uncontested: self.change != Change::ConflictingStart,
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

pub(super) fn target() -> Target {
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

pub(super) fn compose() -> String {
    format!(
        "services:\n  relay:\n    image: example/relay@{IMAGE}\n    environment:\n      DEBUG: ${{CARD_DEBUG}}\n    ports:\n      - target: 8080\n        published: 41001\n        host_ip: 127.0.0.1\n        protocol: tcp\n"
    )
}

pub(super) fn approved(compose: &str, environment: &[u8]) -> Approved {
    Approved {
        target: target(),
        admission_id: ADMISSION,
        compose_sha256: hash(compose.as_bytes()),
        environment_sha256: Some(hash(environment)),
        images: images(),
    }
}
