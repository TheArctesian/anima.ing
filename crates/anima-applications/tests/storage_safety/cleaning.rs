//! H106 with the real planner `work::prune::pruned` and the proposed check P3 of the model. The
//! program has no executor of `docker_prune` today (it answers `type_unknown`), and its item
//! holds classes only. Here the preview and the execution each run the real planner over the
//! inventory of their moment, and P3 compares the IDs that the preview froze.

use std::collections::{BTreeMap, BTreeSet};

use anima_applications::{
    Container, Image, Inventory, Network, Plan, Pruned, Step, work::prune::pruned,
};

use super::{
    ADOPTED, PROJECT, World,
    proposal::{Frozen, Refusal, frozen_checked},
    verbs_and_operands,
};

const ALL: [Pruned; 3] = [Pruned::Containers, Pruned::Networks, Pruned::Images];
const C1: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const C2: &str = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
const C3: &str = "9999999999999999999999999999999999999999999999999999999999999999";
const OF_ADOPTED: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const NET: &str = "anima-0192f6b07c1e7a3b9d2f4e5a6b7c8d9e_default";
const N1: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const N2: &str = "2222222222222222222222222222222222222222222222222222222222222222";
const I1: &str = "sha256:3333333333333333333333333333333333333333333333333333333333333333";
const PULLED: &str =
    "example/app@sha256:4444444444444444444444444444444444444444444444444444444444444444";

/// Network names to the identifiers of one moment: the planner knows only names (`Network`).
type NetworkIds = BTreeMap<String, String>;

fn stopped(id: &str, name: &str, project: &str) -> Container {
    Container {
        id: id.to_owned(),
        name: name.to_owned(),
        project: Some(project.to_owned()),
        folder: None,
        running: false,
        restarts: false,
    }
}

/// Two stopped containers, one unused network and one unused image of the application, and a
/// stopped container of the adopted project.
fn preview_machine() -> (World, Inventory, NetworkIds) {
    let mut world = World::new();
    world.records.applications[0].pulled = vec![PULLED.to_owned()];
    let inventory = Inventory {
        containers: vec![
            stopped(C1, "anima-app-1", PROJECT),
            stopped(C2, "anima-worker-1", PROJECT),
            stopped(OF_ADOPTED, "tracks-web-1", ADOPTED),
        ],
        networks: vec![Network {
            name: NET.to_owned(),
            project: Some(PROJECT.to_owned()),
            used: false,
            of_the_engine: false,
        }],
        volumes: Vec::new(),
        images: vec![Image {
            id: I1.to_owned(),
            pulled_as: vec![PULLED.to_owned()],
            used: false,
            dangling: false,
        }],
    };
    (
        world,
        inventory,
        BTreeMap::from([(NET.to_owned(), N1.to_owned())]),
    )
}

/// The IDs that the commands of a real plan name, with each network name read as its identifier.
fn frozen_of(plan: &Plan, networks: &NetworkIds) -> Frozen {
    let mut frozen = Frozen::default();
    for step in &plan.steps {
        let Step::Run(command) = step else { continue };
        let (verbs, operands) = verbs_and_operands(&command.arguments);
        let owned = operands.iter().map(|&operand| operand.to_owned());
        match verbs.as_slice() {
            ["container", "rm"] => frozen.containers.extend(owned),
            ["image", "rm"] => frozen.images.extend(owned),
            ["network", "rm"] => frozen
                .networks
                .extend(operands.iter().map(|&name| networks[name].clone())),
            other => panic!("not a cleanup command: {other:?}"),
        }
    }
    frozen
}

fn planned((world, inventory, networks): &(World, Inventory, NetworkIds)) -> Frozen {
    let plan = pruned(&ALL, &world.facts(inventory)).expect("a cleanup plan");
    frozen_of(&plan, networks)
}

type Change = fn(&mut World, &mut Inventory, &mut NetworkIds);

const CHANGES: [(&str, Change, &str); 5] = [
    (
        "a container removed after the preview",
        |_, inventory, _| {
            inventory.containers.retain(|container| container.id != C1);
        },
        C1,
    ),
    (
        "a container started again",
        |_, inventory, _| inventory.containers[0].running = true,
        C1,
    ),
    (
        "an image that a container uses now",
        |_, inventory, _| inventory.images[0].used = true,
        I1,
    ),
    (
        "a network made again under the same name",
        |_, _, networks| {
            networks.insert(NET.to_owned(), N2.to_owned());
        },
        N1,
    ),
    (
        "a container whose name is protected now",
        |world, _, _| {
            world.settings.protected = vec!["anima-app-1".to_owned()];
        },
        C1,
    ),
];

#[test]
fn h182_a_stale_frozen_id_refuses_the_whole_cleanup() {
    let preview = planned(&preview_machine());
    assert_eq!(
        preview.containers,
        BTreeSet::from([C1.to_owned(), C2.to_owned()])
    );
    assert_eq!((preview.networks.len(), preview.images.len()), (1, 1));
    for (change, between, stale) in CHANGES {
        let mut now = preview_machine();
        between(&mut now.0, &mut now.1, &mut now.2);
        let outcome = frozen_checked(&preview, &planned(&now));
        assert_eq!(
            outcome,
            Err(Refusal::Stale(BTreeSet::from([stale.to_owned()]))),
            "{change}"
        );
    }
}

/// A candidate that appeared after the preview stays: the classes-only plan of today names it,
/// the frozen set does not.
#[test]
fn h182_a_cleanup_removes_only_the_frozen_ids_and_leaves_out_a_new_candidate() {
    let preview = planned(&preview_machine());
    let mut now = preview_machine();
    now.1.containers.push(stopped(C3, "anima-job-1", PROJECT));
    let today = planned(&now);
    assert!(today.containers.contains(C3));
    assert_eq!(frozen_checked(&preview, &today), Ok(preview.clone()));
    assert!(!preview.containers.contains(C3) && !preview.containers.contains(OF_ADOPTED));
}
