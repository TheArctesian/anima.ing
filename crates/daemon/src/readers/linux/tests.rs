use std::fs;
use std::path::Path;

use daemon_core::readings::BatteryState;

use super::assemble;
use super::files::{PROC_FILES, Roots, read};

const PROC: [(&str, &str); 6] = [
    (
        "stat",
        "cpu  100 20 300 4000 50 6 7 0 0 0\ncpu0 50 10 150 2000 25 3 3 0 0 0\n",
    ),
    (
        "meminfo",
        "MemTotal:       16000000 kB\nMemFree:         2000000 kB\nMemAvailable:    8000000 kB\nBuffers: 100 kB\nCached: 200 kB\nSwapTotal: 1000 kB\nSwapFree: 500 kB\n",
    ),
    (
        "net/dev",
        "Inter-|   Receive                                                |  Transmit\n face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed\n    lo: 1000 10 0 0 0 0 0 0 1000 10 0 0 0 0 0 0\n  eth0: 5000 50 0 0 0 0 0 0 7000 70 0 0 0 0 0 0\n",
    ),
    ("uptime", "12345.67 54321.00\n"),
    ("loadavg", "0.50 1.25 2.00 1/200 999\n"),
    (
        "diskstats",
        "   8       0 sda 100 0 2000 50 200 0 4000 80 0 90 130\n",
    ),
];

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().expect("a parent")).expect("dirs");
    fs::write(path, text).expect("a file");
}

fn supply(root: &Path, name: &str, files: &[(&str, &str)]) {
    for (file, text) in files {
        write(root, &format!("{name}/{file}"), text);
    }
}

fn trees() -> (tempfile::TempDir, tempfile::TempDir) {
    let proc = tempfile::tempdir().expect("proc");
    for (name, text) in PROC {
        write(proc.path(), name, text);
    }
    let power = tempfile::tempdir().expect("power_supply");
    supply(
        power.path(),
        "BAT0",
        &[
            ("type", "Battery\n"),
            ("present", "1\n"),
            ("capacity", "81\n"),
            ("status", "Discharging\n"),
            ("time_to_empty_now", "3600\n"),
            ("energy_full", "50000000\n"),
            ("energy_full_design", "60000000\n"),
        ],
    );
    supply(power.path(), "AC", &[("type", "Mains\n")]);
    supply(
        power.path(),
        "hidpp_battery_0",
        &[
            ("type", "Battery\n"),
            ("scope", "Device\n"),
            ("capacity", "40\n"),
        ],
    );
    (proc, power)
}

fn reading_of_the_fake_trees() -> daemon_core::readings::Reading {
    let (proc, power) = trees();
    let files = read(&Roots {
        proc: proc.path(),
        power_supply: power.path(),
    });
    assemble(files, None, None)
}

fn fixture(name: &str) -> &'static [u8] {
    PROC.iter()
        .find(|(file, _)| *file == name)
        .map(|(_, text)| text.as_bytes())
        .expect("a fixture")
}

#[test]
fn met_002_a_fake_proc_gives_the_reading_of_the_proc_parsers() {
    let reading = reading_of_the_fake_trees();
    assert_eq!(
        reading.cpu,
        daemon_core::readings::linux::cpu(fixture("stat"))
    );
    assert!(reading.cpu.is_some());
    assert_eq!(
        reading.memory.map(|m| m.total_bytes),
        Some(16_000_000 * 1024)
    );
    assert_eq!(reading.uptime_seconds, Some(12345.67));
    assert_eq!(reading.load.map(|l| l.one), Some(0.5));
    assert_eq!(
        reading.interfaces,
        daemon_core::readings::linux::interfaces(fixture("net/dev"))
    );
    assert_eq!(reading.drive_counters.len(), 1);
    assert_eq!(reading.drives, None);
}

const DF: &[u8] = b"Filesystem 1-blocks Used Available Capacity Mounted on\n\
/dev/sda1 1000 400 600 40% /\n/dev/sdb1 700 700 0 100% /mnt/cd\n";

fn disks_with(tables: &[(&str, &str)]) -> Vec<String> {
    let (proc, power) = trees();
    for (name, text) in tables {
        write(proc.path(), name, text);
    }
    let files = read(&Roots {
        proc: proc.path(),
        power_supply: power.path(),
    });
    let disks = assemble(files, Some(DF), None).disks;
    disks.into_iter().map(|disk| disk.mount).collect()
}

/// The unit of the daemon makes each mount that the daemon itself sees read-only.
const OWN: (&str, &str) = (
    "self/mountinfo",
    "1 0 8:1 / / ro,nosuid - ext4 /dev/sda1 rw\n2 1 8:17 / /mnt/cd ro,nosuid - iso9660 /dev/sdb1 ro\n",
);

#[test]
fn met_002_the_sandbox_of_the_unit_hides_no_disk() {
    let computer = (
        "1/mounts",
        "/dev/sda1 / ext4 rw 0 0\n/dev/sdb1 /mnt/cd iso9660 ro 0 0\n",
    );
    assert_eq!(disks_with(&[computer, OWN]), ["/"]);
    assert_eq!(disks_with(&[OWN]), ["/"], "process 1 is hidden");
}

#[test]
fn met_032_a_fake_power_supply_folder_gives_the_battery_and_only_the_battery() {
    let batteries = reading_of_the_fake_trees()
        .batteries
        .expect("a power_supply folder was there");
    assert_eq!(batteries.len(), 1);
    assert_eq!(batteries[0].name, "BAT0");
    assert_eq!(batteries[0].percent, Some(81.0));
    assert_eq!(batteries[0].state, BatteryState::Discharging);
    assert_eq!(batteries[0].seconds_left, Some(3600));
    assert_eq!(batteries[0].health_percent, Some(83));
}

#[test]
fn met_032_a_missing_folder_or_file_leaves_only_its_own_field_unknown() {
    let proc = tempfile::tempdir().expect("proc");
    for (name, text) in PROC {
        if name != "loadavg" {
            write(proc.path(), name, text);
        }
    }
    let nowhere = proc.path().join("no-power-supply");
    let reading = assemble(
        read(&Roots {
            proc: proc.path(),
            power_supply: &nowhere,
        }),
        None,
        None,
    );
    assert!(reading.load.is_none());
    assert!(reading.cpu.is_some());
    assert!(reading.batteries.is_none());
    assert_eq!(PROC_FILES.len(), PROC.len());
}
