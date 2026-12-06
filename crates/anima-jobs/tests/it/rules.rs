//! The pure rules of the unit of the jobs: the network rule (R-NEW-jobspublic), the cgroup and the
//! file system of the job folders, and the files of the admin step (PRO-064 to PRO-066).

use std::net::IpAddr;

use anima_jobs::{
    network::{
        addresses::{is_public, network},
        deny, stun,
    },
    settings::Settings,
    unit::{cgroup, disk, setup},
};

fn address(text: &str) -> IpAddr {
    text.parse().expect("an address")
}

#[test]
fn r_jobspublic_only_addresses_outside_the_fixed_ranges_are_public() {
    for public in ["203.0.113.7", "8.8.8.8", "2001:db8::7", "::ffff:8.8.8.8"] {
        assert!(is_public(address(public)), "{public}");
    }
    for local in [
        "127.0.0.1",
        "10.1.2.3",
        "172.20.0.1",
        "192.168.1.1",
        "169.254.1.1",
        "100.64.0.1",
        "100.127.255.254",
        "0.0.0.0",
        "224.0.0.1",
        "255.255.255.255",
        "::1",
        "fe80::1",
        "fd00::1",
        "::",
        "ff02::1",
        "::ffff:192.168.1.1",
    ] {
        assert!(!is_public(address(local)), "{local}");
    }
    assert!(is_public(address("100.128.0.1")));
}

#[test]
fn r_jobspublic_the_root_step_takes_at_most_sixteen_public_addresses_of_a_request() {
    let text = "203.0.113.7\n192.168.1.1\nnot an address\n0.0.0.0/0\nany\n 2001:db8::7 \n";
    assert_eq!(
        deny::parse(text),
        [address("203.0.113.7"), address("2001:db8::7")]
    );
    let many = (1..=40)
        .map(|n| format!("203.0.113.{n}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(deny::parse(&many).len(), deny::MOST);
    let asked = [address("203.0.113.7"), address("2001:db8::7")];
    assert_eq!(deny::parse(&deny::request_text(&asked)), asked);
}

#[test]
fn r_jobspublic_the_rule_keeps_the_fixed_ranges_and_adds_each_network_and_address_once() {
    let networks = ["203.0.113.0/24".to_owned(), "203.0.113.0/24".to_owned()];
    let rule = deny::rule(
        &[
            address("203.0.113.9"),
            address("203.0.113.7"),
            address("203.0.113.9"),
        ],
        &networks,
    );
    assert_eq!(
        rule,
        format!("{} 203.0.113.0/24 203.0.113.7 203.0.113.9", deny::RANGES)
    );
    assert_eq!(deny::rule(&[], &[]), deny::RANGES);
    assert!(
        setup::UNIT_TEXT.contains(&format!("\nIPAddressDeny={}\n", deny::RANGES)),
        "the unit and the root step name the same ranges"
    );
}

#[test]
fn r_jobspublic_the_request_is_written_whole_and_read_as_a_plain_file_only() {
    let folder = tempfile::tempdir().expect("a folder");
    let request = folder.path().join("deny");
    deny::ask(&request, &[address("203.0.113.7")]).expect("the request");
    deny::ask(&request, &[address("203.0.113.8")]).expect("a second request");
    assert_eq!(deny::read_request(&request).expect("read"), "203.0.113.8\n");
    let link = folder.path().join("link");
    std::os::unix::fs::symlink(&request, &link).expect("a link");
    assert!(deny::read_request(&link).is_err());
    assert!(deny::read_request(folder.path()).is_err());
}

#[test]
fn r_jobspublic_the_router_address_is_the_xor_mapped_address_of_the_answer() {
    let transaction = [7; 12];
    let request = stun::request(transaction);
    assert_eq!(&request[..8], &[0, 1, 0, 0, 0x21, 0x12, 0xA4, 0x42]);
    // A binding success with a SOFTWARE attribute of 3 bytes, then XOR-MAPPED-ADDRESS of
    // 203.0.113.7, port 54321.
    let mut answer = vec![0x01, 0x01, 0, 20, 0x21, 0x12, 0xA4, 0x42];
    answer.extend(transaction);
    answer.extend([0x80, 0x22, 0, 3, b'a', b'b', b'c', 0]);
    let port = 0xD431_u16 ^ 0x2112; // port 54321
    let bits = u32::from_be_bytes([203, 0, 113, 7]) ^ 0x2112_A442;
    answer.extend([0, 0x20, 0, 8, 0, 1]);
    answer.extend(port.to_be_bytes());
    answer.extend(bits.to_be_bytes());
    assert_eq!(
        stun::mapped(&answer, transaction),
        Some(address("203.0.113.7"))
    );
    assert_eq!(stun::mapped(&answer, [8; 12]), None, "another transaction");
    assert_eq!(
        stun::mapped(&answer[..30], transaction),
        None,
        "a short answer"
    );
    let mut error = answer.clone();
    error[1] = 0x11;
    assert_eq!(stun::mapped(&error, transaction), None, "an error answer");
}

#[test]
fn r_jobspublic_the_rule_denies_the_network_of_a_public_interface_up_to_a_lan_size() {
    assert_eq!(
        network(address("203.0.113.77"), 24).as_deref(),
        Some("203.0.113.0/24")
    );
    assert_eq!(
        network(address("2001:db8:5:6::9"), 64).as_deref(),
        Some("2001:db8:5:6::/64")
    );
    assert_eq!(
        network(address("203.0.113.77"), 32),
        None,
        "a whole address"
    );
    assert_eq!(
        network(address("203.0.113.77"), 4),
        None,
        "wider than a LAN"
    );
    assert_eq!(network(address("2001:db8::9"), 8), None, "wider than a LAN");
    assert_eq!(network(address("192.168.1.7"), 24), None, "a fixed range");
}

#[test]
fn sf_jobscgroup_a_job_runs_below_its_unit_and_outside_the_cgroup_of_the_program() {
    let unit = std::path::Path::new("/sys/fs/cgroup/system.slice/anima-jobs.service");
    let job = "0::/system.slice/anima-jobs.service/libpod-1/container\n";
    assert_eq!(
        cgroup::of_job(unit, job).as_deref(),
        Some(unit.join("libpod-1/container").as_path())
    );
    for text in [
        "0::/system.slice/anima-jobs.service\n",
        "0::/system.slice/anima-jobs.service/supervisor/x\n",
        "0::/user.slice/user-1000.slice/libpod-1\n",
        "0::/system.slice/anima-jobs.service/../x\n",
        "1:name=systemd:/system.slice/anima-jobs.service/x\n",
    ] {
        assert_eq!(cgroup::of_job(unit, text), None, "{text}");
    }
    assert!(cgroup::is_limit("268435456\n"));
    assert!(cgroup::is_limit("200000 100000\n"));
    assert!(!cgroup::is_limit("max\n"));
    assert!(!cgroup::is_limit("max 100000\n"));
    assert!(!cgroup::is_limit(""));
}

#[test]
fn sf_jobscgroup_the_program_finds_the_cgroup_of_its_unit_and_the_missing_controllers() {
    let unit = "/sys/fs/cgroup/system.slice/anima-jobs.service";
    for text in [
        "0::/system.slice/anima-jobs.service\n",
        "0::/system.slice/anima-jobs.service/supervisor\n",
    ] {
        assert_eq!(
            cgroup::unit_of(text).as_deref(),
            Some(std::path::Path::new(unit))
        );
    }
    assert_eq!(cgroup::unit_of("1:name=systemd:/x\n"), None, "cgroup v1");
    assert_eq!(cgroup::unit_of("0::/\n"), None, "the root cgroup");
    assert_eq!(cgroup::unit_of("0::/a/../b\n"), None);
    assert_eq!(cgroup::missing("cpu io memory pids\n"), Vec::<&str>::new());
    assert_eq!(cgroup::missing("memory io"), ["pids", "cpu"]);
}

#[test]
fn sf_jobsdisk_the_file_system_of_the_jobs_keeps_a_quarter_of_the_free_space() {
    let gib = 1u64 << 30;
    assert_eq!(disk::size(40 * gib, 400 * gib), Some(40 * gib));
    assert_eq!(disk::size(40 * gib, 20 * gib), Some(15 * gib));
    assert_eq!(disk::size(40 * gib, gib), None);
    assert_eq!(disk::size(gib / 2, 400 * gib), None);
}

#[test]
fn sf_jobsadmin_setup_writes_each_file_from_the_texts_of_the_program() {
    let base = tempfile::tempdir().expect("a base");
    let hub = [address("203.0.113.7")];
    let files = setup::files(1000, &hub);
    setup::write(base.path(), &files).expect("the files");
    setup::write(base.path(), &files).expect("the files again");
    let read = |path: &str| {
        std::fs::read_to_string(base.path().join(path.trim_start_matches('/'))).expect(path)
    };
    let settings: Settings = serde_json::from_str(&read(setup::SETTINGS)).expect("settings");
    assert_eq!(settings.daemon_uid, 1000);
    assert_eq!(settings.image.as_str(), setup::IMAGE);
    assert_eq!(settings.hub, hub);
    assert_eq!(read(setup::RESOLVERS), setup::RESOLVERS_TEXT);
    let unit = read(setup::UNIT_FILE);
    assert!(unit.contains(&format!(
        "ExecStart={} serve {}",
        setup::PROGRAM,
        setup::SETTINGS
    )));
    assert!(unit.contains(&format!(
        "ExecStartPre=+{} disk {}",
        setup::PROGRAM,
        setup::SETTINGS
    )));
    assert!(unit.contains(disk::MOUNTED));
    assert!(read(setup::DENY_UNIT_FILE).contains(&format!("ExecStart={} deny", setup::PROGRAM)));
    assert!(read(setup::DENY_PATH_FILE).contains("PathChanged=/run/anima-jobs/deny"));
    let left: Vec<_> = walk(base.path())
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "next")
        })
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

fn walk(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("a folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}
