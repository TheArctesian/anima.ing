//! Names that try to be more than a name.
use serde_json::json;

use super::{ANNA, House, add_request};
use crate::people::Right;

const NAMES: [&str; 8] = [
    "x]\npath = /\n[y",
    "x\nguest ok = yes",
    "%H",
    "global",
    "homes",
    "a\" root = \"b",
    "x;y",
    "x\\",
];

#[test]
fn a_hostile_name_of_a_folder_is_never_in_the_configuration() {
    let (mut house, anna) = House::with_anna();
    let read = |house: &House| std::fs::read_to_string(house.path("run/samba/smb.conf")).unwrap();
    let before = read(&house);
    for name in NAMES {
        house.folders(&[(house.films, "Films", false), (house.photos, name, false)]);
        let both = [(house.films, "write"), (house.photos, "write")];
        let refused = house.set_folders(anna, &both).unwrap_err();
        assert_eq!(refused.code(), "bad_folder_name", "{name}");
        assert_eq!(read(&house), before, "{name}");
    }
    // A shared folder can get such a name later. Only that one closes.
    house.folders(&[
        (house.films, "Films", false),
        (house.photos, "Photos", false),
    ]);
    house
        .set_folders(anna, &[(house.films, "write"), (house.photos, "write")])
        .unwrap();
    for name in NAMES {
        house.folders(&[(house.films, "Films", false), (house.photos, name, false)]);
        house.ask(&json!({"action": "follow"})).unwrap();
        assert_eq!(read(&house), before, "{name}");
        assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
    }
}

#[test]
fn a_hostile_name_of_a_person_is_refused() {
    let (mut house, _) = House::with_anna();
    let hostile = [
        "Ben\n!root = *",
        "*",
        "@wheel",
        "Ben\" \"Anna",
        "root",
        "anima-person-01",
    ];
    for name in NAMES
        .into_iter()
        .filter(|name| !["global", "homes"].contains(name))
        .chain(hostile)
    {
        let request = add_request((name, "battery staple"), &[(house.films, "read")]);
        assert_eq!(house.code(&request), "bad_name", "{name}");
    }
}

/// The whole of each file, so that a changed option is always seen.
#[test]
fn the_files_are_exactly_these() {
    let (mut house, _) = House::with_anna();
    house.add(("Zoë O'Neil", "battery staple"), &[(house.films, "read")]);
    let read = |name: &str| std::fs::read_to_string(house.path("run").join(name)).unwrap();
    let configuration = read("samba/smb.conf");
    let run = house.path("run");
    let end = format!(
        "interfaces = 192.168.1.10\npassdb backend = smbpasswd:{run}/keys/smbpasswd\nusername map = {run}/samba/people\n
[Films]
path = /persist/folders/{films}/data
force user = anima-files
force group = anima-files
create mask = 0660
force create mode = 0660
directory mask = 0770
force directory mode = 0770
guest ok = no
browseable = yes
read only = yes
valid users = anima-person-01 anima-person-02
write list = anima-person-01
",
        run = run.display(),
        films = house.films
    );
    assert!(configuration.ends_with(&end), "{configuration}");
    assert!(!configuration.contains("[homes]") && !configuration.contains("include"));
    assert_eq!(
        read("samba/people"),
        "!anima-person-01 = \"Anna\"\n!anima-person-02 = \"Zoë O'Neil\"\n"
    );
    let none = "X".repeat(32);
    let keys = read("keys/smbpasswd");
    let mut lines = keys.lines();
    let first = lines.next().unwrap();
    assert!(
        first.starts_with(&format!("anima-person-01:60700:{none}:")),
        "{first}"
    );
    assert!(first.ends_with(":[U          ]:LCT-60000000:"), "{first}");
    assert!(lines.next().unwrap().starts_with("anima-person-02:60701:"));
    assert_eq!(read("wsdd.env"), "INTERFACE=eth0\n");
    let apple = read("avahi.conf");
    for line in [
        "allow-interfaces=eth0",
        "use-ipv6=no",
        "publish-aaaa-on-ipv4=no",
    ] {
        assert!(apple.lines().any(|known| known == line), "{line}");
    }
}

/// Each of these closes a way around the rules. A line that is missing opens it again.
#[test]
fn the_options_that_close_a_way_are_there() {
    let (house, _) = House::with_anna();
    let configuration = std::fs::read_to_string(house.path("run/samba/smb.conf")).unwrap();
    for option in [
        "map to guest = Never",
        "invalid users = root",
        "server min protocol = SMB3_00",
        "server signing = mandatory",
        "server smb encrypt = required",
        "ntlm auth = ntlmv2-only",
        "smb ports = 445",
        "bind interfaces only = yes",
        "load printers = no",
        "follow symlinks = no",
        "wide links = no",
        "allow insecure wide links = no",
        "smb3 unix extensions = no",
        "nt acl support = no",
        "durable handles = no",
        "access based share enum = yes",
        "veto files = /.anima-*/",
        "vfs objects = fruit streams_xattr",
        "usershare max shares = 0",
        "registry shares = no",
        "restrict anonymous = 2",
        "disable netbios = yes",
        "disable spoolss = yes",
        "delete veto files = no",
        "check password script = exit 1",
        "oplocks = no",
        "level2 oplocks = no",
        "smb2 leases = no",
        "log level = 0 auth_audit:2",
    ] {
        let lines = configuration.lines().filter(|line| *line == option);
        assert_eq!(lines.count(), 1, "{option}");
    }
}

#[test]
fn the_files_with_passwords_are_only_for_root() {
    use std::os::unix::fs::PermissionsExt as _;
    let (house, _) = House::with_anna();
    for name in [
        "people.json",
        "run/keys/smbpasswd",
        "run/samba/smb.conf",
        "run/samba/people",
    ] {
        let mode = std::fs::metadata(house.path(name))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "{name}");
        let text = std::fs::read_to_string(house.path(name)).unwrap();
        assert!(!text.contains(ANNA.1), "{name}");
    }
}
