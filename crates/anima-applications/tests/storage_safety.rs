//! Disposable tests of task H182 (H105 to H107, R-849, R-869, K10 Sections 6.4.8 and 6.4.10).
//! Most of them test a model, not the applications program: a synthetic engine (`engine.rs`)
//! with the Docker facts D1 to D3 and D5 of the review record (D4 is assumed), and the proposed
//! checks P1 to P3 and the R-849 count (`proposal.rs`). The cleanup tests and the purge tests
//! also run the real pure planners `work::prune::pruned` and `work::removal::removed`, and the
//! purge tests run the Docker commands of a real plan on the model. They run no Docker and write
//! no disk. The review record `docs/research/hosting/h182-storage-safety.md` gives each
//! assumption and what these tests do not prove. Delete these tests when the tests of the real
//! checks land (T2, T3 and T6 of the record).

#[path = "storage_safety/attaching.rs"]
mod attaching;
#[path = "storage_safety/cleaning.rs"]
mod cleaning;
#[path = "storage_safety/engine.rs"]
mod engine;
#[path = "storage_safety/proposal.rs"]
mod proposal;
#[path = "storage_safety/purging.rs"]
mod purging;

use anima_applications::{
    EngineKind, Installed, Inventory, PairFile, Paths, Records, Settings,
    settings::{Adopted, Machine, Managed},
    work::Facts,
};

const APPLICATION: &str = "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e";
/// The Compose project of [`APPLICATION`] (`anima-` and the UUID with no `-`).
const PROJECT: &str = "anima-0192f6b07c1e7a3b9d2f4e5a6b7c8d9e";
/// A project that the owner of the machine adopted (K10 Section 6.4.3): the second installation.
const ADOPTED: &str = "tracks";
const SOCKET: &str = "/run/docker.sock";
const CONFIGURATION: &str = "/var/lib/anima/docker-configuration";

/// The facts of one machine that the real planners read, apart from the inventory.
struct World {
    settings: Settings,
    paths: Paths,
    records: Records,
}

/// The machine of the tests: 8 GiB of memory, 4 processors and no graphics device.
static MACHINE: Machine = Machine {
    memory_bytes: 8 << 30,
    processors: 4,
    free_disk_bytes: 100 << 30,
    device_groups: Vec::new(),
    networks_in_use: anima_applications::final_form::subnets::InUse {
        blocks: Vec::new(),
        engine: Vec::new(),
    },
};

impl World {
    /// Managed applications on, "The hub may delete volumes" on, and [`APPLICATION`] installed
    /// with no `files/`, so that a removal goes by the project label (K10 Section 6.4.8).
    fn new() -> Self {
        let mut settings = Settings::after_install();
        settings.managed = Some(Managed {
            engine: EngineKind::System,
            socket: SOCKET.to_owned(),
            docker: "/usr/bin/docker".to_owned(),
            compose: "/usr/libexec/docker/cli-plugins/docker-compose".to_owned(),
            accepted_user: 1000,
            set_on_at: 1_795_000_000,
        });
        settings.hub_may_delete_volumes = true;
        settings.adopted = vec![Adopted {
            name: ADOPTED.to_owned(),
            folder: "/srv/tracks".to_owned(),
            files: vec!["/srv/tracks/compose.yaml".to_owned()],
        }];
        Self {
            settings,
            paths: Paths {
                docker: "/usr/bin/docker".to_owned(),
                compose: "/usr/libexec/docker/cli-plugins/docker-compose".to_owned(),
                socket: SOCKET.to_owned(),
                configuration: CONFIGURATION.to_owned(),
                root: "/var/lib/anima/applications".to_owned(),
            },
            records: Records {
                applications: vec![Installed {
                    application: APPLICATION.to_owned(),
                    has_files: false,
                    current: Vec::new(),
                    kept: None,
                    pulled: Vec::new(),
                    subnets: Vec::new(),
                }],
            },
        }
    }

    fn facts<'a>(&'a self, inventory: &'a Inventory) -> Facts<'a> {
        Facts {
            settings: &self.settings,
            paths: &self.paths,
            inventory,
            records: &self.records,
            pair: PairFile::Missing,
            machine: &MACHINE,
            busy: false,
        }
    }
}

/// The verbs and the operands of one Docker command of a real plan: the words between the
/// first four arguments (`--host` and `--config`) and `--`, and the words after `--`.
fn verbs_and_operands(arguments: &[String]) -> (Vec<&str>, Vec<&str>) {
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    assert_eq!(
        words[..4],
        [
            "--host",
            "unix:///run/docker.sock",
            "--config",
            CONFIGURATION
        ]
    );
    let split = words
        .iter()
        .position(|word| *word == "--")
        .expect("the operands come after --");
    (words[4..split].to_vec(), words[split + 1..].to_vec())
}
