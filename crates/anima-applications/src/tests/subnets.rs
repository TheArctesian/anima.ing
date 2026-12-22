//! One subnet for each network of a managed project (K10 Section 6.4.4, HOST-069; task H321).

use compose_rules::Rule;
use serde_json::Value;

use super::{
    PROJECT, World,
    applying::{COMPOSE, digests, plan, prepare},
};
use crate::{
    Refusal, Step,
    final_form::subnets::{self, Block, MAX_RECORDED, Note, Subnet},
    work::apply::final_form_of,
};

fn block(text: &str) -> Block {
    Block::parse(text).expect("an IPv4 network")
}

fn subnet(network: &str, text: &str) -> Subnet {
    Subnet {
        network: network.to_owned(),
        block: block(text),
    }
}

/// The `networks` member of the final form of [`COMPOSE`] in `world`.
fn networks(world: &World) -> Value {
    let prepared = prepare(world, COMPOSE).expect("the files pass");
    let form = final_form_of(&prepared, &digests(), &world.facts()).expect("a final form");
    let text: Value = serde_json::from_str(&form.text).expect("JSON");
    text["networks"].clone()
}

fn subnet_of(networks: &Value, name: &str) -> Value {
    networks[name]["ipam"]["config"][0]["subnet"].clone()
}

#[test]
fn host_069_each_network_of_the_project_gets_its_own_subnet_of_the_range() {
    let world = World::new();
    let networks = networks(&world);
    // `db` names the declared `inner`; `app` names no network, so Compose makes `default`.
    assert_eq!(subnet_of(&networks, "inner"), "10.231.0.0/26");
    assert_eq!(networks["inner"]["internal"], true);
    assert_eq!(subnet_of(&networks, "default"), "10.231.0.64/26");
    assert_eq!(
        networks["default"].as_object().map(serde_json::Map::len),
        Some(1)
    );
}

#[test]
fn host_069_a_recorded_subnet_is_kept_and_a_new_one_skips_each_network_in_use() {
    let mut world = World::new();
    world.records.applications[0].subnets = vec![subnet("default", "10.231.7.192/26")];
    world.machine.networks_in_use.blocks = vec![block("10.231.0.0/25"), block("10.231.0.130/32")];
    let networks = networks(&world);
    assert_eq!(subnet_of(&networks, "default"), "10.231.7.192/26");
    assert_eq!(subnet_of(&networks, "inner"), "10.231.0.192/26");
}

#[test]
fn host_069_with_no_free_subnet_the_engine_chooses_and_the_program_says_so() {
    let mut world = World::new();
    world.machine.networks_in_use.blocks = vec![block("10.0.0.0/8")];
    let networks = networks(&world);
    assert_eq!(networks["inner"].get("ipam"), None);
    assert_eq!(networks.get("default"), None);
    assert_eq!(
        plan(&world, false).subnet_notes,
        [
            ("inner".to_owned(), Note::None),
            ("default".to_owned(), Note::None)
        ]
    );
}

/// The record that the plan of `world` writes.
fn written_record(world: &World) -> Vec<Subnet> {
    let steps = plan(world, false).plan.steps;
    steps
        .iter()
        .find_map(|step| match step {
            Step::Write { path, content } if path.ends_with("/files/subnets.json") => {
                subnets::recorded(content)
            }
            _ => None,
        })
        .expect("a record")
}

#[test]
fn host_069_a_network_that_exists_keeps_the_subnet_of_the_engine_and_loses_its_record() {
    let mut world = World::new();
    world.records.applications[0].subnets = vec![subnet("default", "10.231.7.192/26")];
    world.machine.networks_in_use.engine = vec![
        (format!("{PROJECT}_default"), vec![block("172.18.0.0/16")]),
        (
            format!("{PROJECT}_inner"),
            vec![block("10.231.0.0/26"), block("10.231.0.64/26")],
        ),
    ];
    let networks = networks(&world);
    // An ipam that is not the one of the network would make Compose make the network again.
    assert_eq!(networks.get("default"), None);
    assert_eq!(networks["inner"].get("ipam"), None);
    assert_eq!(
        plan(&world, false).subnet_notes,
        [
            ("inner".to_owned(), Note::Engine),
            ("default".to_owned(), Note::Engine)
        ]
    );
    assert_eq!(written_record(&world), []);
}

#[test]
fn host_069_a_network_that_exists_with_a_subnet_of_the_range_and_no_record_keeps_its_ipam() {
    // The administrator removed an unreadable `files/subnets.json` (K10 Section 6.4.4).
    let mut world = World::new();
    world.machine.networks_in_use.engine = vec![
        (format!("{PROJECT}_inner"), vec![block("10.231.0.0/26")]),
        (format!("{PROJECT}_default"), vec![block("10.231.0.64/26")]),
    ];
    let networks = networks(&world);
    assert_eq!(subnet_of(&networks, "inner"), "10.231.0.0/26");
    assert_eq!(subnet_of(&networks, "default"), "10.231.0.64/26");
    assert_eq!(plan(&world, false).subnet_notes, []);
    assert_eq!(
        written_record(&world),
        [
            subnet("inner", "10.231.0.0/26"),
            subnet("default", "10.231.0.64/26")
        ]
    );
}

#[test]
fn host_069_the_entries_of_the_bridge_of_a_network_that_exists_are_no_overlap() {
    let mut world = World::new();
    world.records.applications[0].subnets = vec![subnet("inner", "10.231.0.0/26")];
    world.machine.networks_in_use.engine =
        vec![(format!("{PROJECT}_inner"), vec![block("10.231.0.0/26")])];
    // The route of the bridge, the address of its gateway and its broadcast address.
    let trie = "Main:\n  +-- 10.231.0.0/26 2 0 2\n     |-- 10.231.0.0\n        /26 link UNICAST\n\
        Local:\n  +-- 10.231.0.0/26 2 0 2\n     |-- 10.231.0.1\n        /32 host LOCAL\n\
        \x20    |-- 10.231.0.63\n        /32 link BROADCAST\n";
    world.machine.networks_in_use.blocks = subnets::routes(trie);
    assert_eq!(subnet_of(&networks(&world), "inner"), "10.231.0.0/26");
    assert_eq!(plan(&world, false).subnet_notes, []);
}

#[test]
fn host_069_a_network_that_exists_with_its_recorded_subnet_keeps_it_and_its_overlap_is_noted() {
    let mut world = World::new();
    world.records.applications[0].subnets = vec![subnet("inner", "10.231.0.0/26")];
    world.machine.networks_in_use.engine =
        vec![(format!("{PROJECT}_inner"), vec![block("10.231.0.0/26")])];
    // Its own bridge, and a route of a VPN that came after it.
    world.machine.networks_in_use.blocks = vec![block("10.231.0.0/26"), block("10.231.0.0/16")];
    let networks = networks(&world);
    assert_eq!(subnet_of(&networks, "inner"), "10.231.0.0/26");
    let notes = plan(&world, false).subnet_notes;
    assert!(
        notes.contains(&("inner".to_owned(), Note::Overlap)),
        "{notes:?}"
    );
}

#[test]
fn host_069_a_recorded_subnet_that_a_route_now_overlaps_is_given_again() {
    let mut world = World::new();
    world.records.applications[0].subnets = vec![subnet("inner", "10.231.0.0/26")];
    world.machine.networks_in_use.blocks = vec![block("10.231.0.0/24")];
    let networks = networks(&world);
    assert_eq!(subnet_of(&networks, "inner"), "10.231.1.0/26");
    assert_eq!(subnet_of(&networks, "default"), "10.231.1.64/26");
    assert_eq!(
        plan(&world, false).subnet_notes,
        [("inner".to_owned(), Note::Overlap)]
    );
    assert_eq!(written_record(&world)[0], subnet("inner", "10.231.1.0/26"));
}

#[test]
fn host_069_the_plan_records_the_subnets_before_the_start() {
    let mut world = World::new();
    let old: Vec<Subnet> = (0..MAX_RECORDED)
        .map(|index| subnet(&format!("old{index}"), &format!("10.231.{index}.0/26")))
        .collect();
    world.records.applications[0].subnets = old;
    let steps = plan(&world, false).plan.steps;
    let written = steps.iter().position(
        |step| matches!(step, Step::Write { path, .. } if path.ends_with("/files/subnets.json")),
    );
    let start = steps
        .iter()
        .position(|step| matches!(step, Step::ApplyVersion { .. }));
    assert!(written.expect("a record") < start.expect("a start"));
    let Some(Step::Write { content, .. }) = written.map(|index| &steps[index]) else {
        unreachable!()
    };
    let record = subnets::recorded(content).expect("a record that the program reads");
    assert_eq!(record.len(), MAX_RECORDED);
    assert_eq!(record[0].network, "inner");
    assert_eq!(record[1].network, "default");
    assert_eq!(record[2], subnet("old0", "10.231.0.0/26"));
    assert!(record.iter().all(|one| one.block.is_of_the_range()));
}

#[test]
fn host_069_a_file_that_names_ipam_is_refused() {
    let world = World::new();
    let compose = COMPOSE.replace(
        "    internal: true\n",
        "    internal: true\n    ipam:\n      config:\n        - subnet: 10.231.0.0/26\n",
    );
    assert!(matches!(
        prepare(&world, &compose),
        Err(Refusal::FileNotPermitted {
            rule: Rule::KeyNotPermitted,
            ..
        })
    ));
}

#[test]
fn host_069_the_program_reads_only_a_record_that_it_could_have_written() {
    let record = vec![
        subnet("default", "10.231.0.0/26"),
        subnet("inner", "10.231.3.64/26"),
    ];
    let written = subnets::written(&record);
    assert_eq!(subnets::recorded(&written), Some(record));
    for refused in [
        r#"[{"network":"default","subnet":"192.168.1.0/26"}]"#,
        r#"[{"network":"default","subnet":"10.231.0.0/24"}]"#,
        r#"[{"network":"default","subnet":"10.231.0.1/26"}]"#,
        r#"[{"network":"a","subnet":"10.231.0.0/26"},{"network":"a","subnet":"10.231.0.64/26"}]"#,
        r#"[{"network":"a","subnet":"10.231.0.0/26"},{"network":"b","subnet":"10.231.0.0/26"}]"#,
        r#"[{"network":"A b","subnet":"10.231.0.0/26"}]"#,
        r#"[{"network":"a","subnet":"10.231.0.0/26","gateway":"x"}]"#,
    ] {
        assert_eq!(subnets::recorded(refused.as_bytes()), None, "{refused}");
    }
}

#[test]
fn host_069_the_routes_of_each_table_of_linux_are_read_but_the_default_throw_and_local() {
    // `/proc/net/fib_trie` with the table 52 of Tailscale and a table of a policy rule.
    let trie = "Main:\n  +-- 0.0.0.0/0 3 0 5\n     |-- 0.0.0.0\n        /0 universe UNICAST\n\
        \x20    +-- 172.16.0.0/12 2 0 2\n        |-- 172.17.0.0\n           /16 link UNICAST\n\
        \x20       |-- 224.0.0.0\n           /4 universe MULTICAST\n\
        Local:\n  +-- 172.17.0.0/16 2 0 2\n     |-- 172.17.0.1\n        /32 host LOCAL\n\
        \x20    |-- 172.17.255.255\n        /32 link BROADCAST\n\
        Id 52:\n  +-- 10.0.0.0/8 2 0 2\n     |-- 10.231.0.0\n        /24 link UNICAST\n\
        \x20    |-- 100.100.100.100\n        /32 link UNICAST\n\
        Id 220:\n  |-- 10.232.0.0\n     /16 universe THROW\n";
    assert_eq!(
        subnets::routes(trie),
        vec![
            block("10.231.0.0/24"),
            block("100.100.100.100/32"),
            block("172.17.0.0/16"),
        ]
    );
}

#[test]
fn host_069_the_networks_of_the_engine_are_read_by_name_with_each_ipv4_subnet() {
    let lines = "bridge 172.17.0.0/16 \nanima-x_default 10.231.0.0/26 fd00:1::/64 \nhost \n";
    assert_eq!(
        subnets::engine_networks(lines),
        vec![
            ("bridge".to_owned(), vec![block("172.17.0.0/16")]),
            ("anima-x_default".to_owned(), vec![block("10.231.0.0/26")]),
            ("host".to_owned(), vec![]),
        ]
    );
}

#[test]
fn host_069_a_network_of_the_engine_is_read_without_the_bits_of_its_host() {
    assert_eq!(block("10.231.5.70/26"), block("10.231.5.64/26"));
    assert_eq!(Block::parse("fd00::/64"), None);
    assert_eq!(Block::parse("10.231.0.0/33"), None);
    assert!(block("10.0.0.0/8").overlaps(block("10.231.0.64/26")));
    assert!(!block("10.231.0.0/26").overlaps(block("10.231.0.64/26")));
}
