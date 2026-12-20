//! One subnet for each network of a managed project (K10 Section 6.4.4, HOST-069; task H321).

use compose_rules::Rule;
use serde_json::Value;

use super::{
    World,
    applying::{COMPOSE, digests, plan, prepare},
};
use crate::{
    Refusal, Step,
    final_form::subnets::{self, Block, MAX_RECORDED, Subnet},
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
    world.machine.networks_in_use = vec![block("10.231.0.0/25"), block("10.231.0.130/32")];
    let networks = networks(&world);
    assert_eq!(subnet_of(&networks, "default"), "10.231.7.192/26");
    assert_eq!(subnet_of(&networks, "inner"), "10.231.0.192/26");
}

#[test]
fn host_069_with_no_free_subnet_the_engine_chooses_and_the_program_says_so() {
    let mut world = World::new();
    world.machine.networks_in_use = vec![block("10.0.0.0/8")];
    let networks = networks(&world);
    assert_eq!(networks["inner"].get("ipam"), None);
    assert_eq!(networks.get("default"), None);
    assert_eq!(plan(&world, false).without_subnet, 2);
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
fn host_069_the_routes_of_linux_give_each_network_but_the_default_route() {
    // `/proc/net/route` on a machine whose bytes are in little-endian order.
    let table = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n\
        eth0\t00000000\t0101A8C0\t0003\t0\t0\t100\t00000000\t0\t0\t0\n\
        docker0\t000011AC\t00000000\t0001\t0\t0\t0\t0000FFFF\t0\t0\t0\n\
        wg0\t0000E70A\t00000000\t0001\t0\t0\t0\t00FFFFFF\t0\t0\t0\n";
    if cfg!(target_endian = "little") {
        assert_eq!(
            subnets::routes(table),
            vec![block("172.17.0.0/16"), block("10.231.0.0/24")]
        );
    }
}

#[test]
fn host_069_a_network_of_the_engine_is_read_without_the_bits_of_its_host() {
    assert_eq!(block("10.231.5.70/26"), block("10.231.5.64/26"));
    assert_eq!(Block::parse("fd00::/64"), None);
    assert_eq!(Block::parse("10.231.0.0/33"), None);
    assert!(block("10.0.0.0/8").overlaps(block("10.231.0.64/26")));
    assert!(!block("10.231.0.0/26").overlaps(block("10.231.0.64/26")));
}
