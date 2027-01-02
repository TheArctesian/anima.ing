use super::*;

const NONE: [String; 0] = [];

fn disks(blocks: &[String]) -> Vec<Disk> {
    serde_json::from_str(&format!("[{}]", blocks.join(","))).unwrap()
}

/// A block device as `lsblk` shows it. `mount` is a JSON value.
fn block(path: &str, kind: &str, (format, uuid): (&str, &str), mount: &str) -> String {
    format!(
        r#"{{"path":"/dev/{path}","type":"{kind}","size":64,"model":"Old Disk ","serial":null,"wwn":null,
        "ro":false,"rm":true,"tran":"usb","maj:min":"8:1","fstype":{format},"uuid":"{uuid}","partlabel":null,
        "parttype":null,"label":null,"partn":1,"mountpoints":[{mount}]}}"#
    )
}

fn with(disk: &str, children: &[String]) -> String {
    let start = disk.strip_suffix('}').unwrap();
    format!(r#"{start},"children":[{}]}}"#, children.join(","))
}

fn whole(path: &str, uuid: &str, mount: &str) -> String {
    let empty = block(path, "disk", ("null", ""), "null");
    let part = block(&format!("{path}1"), "part", (r#""ext4""#, uuid), mount);
    with(&empty, &[part])
}

fn names(blocks: &[String], reserved: &[&str]) -> Vec<String> {
    let reserved = reserved.iter().map(|&uuid| uuid.to_owned()).collect();
    let offered = offered(&disks(blocks), &reserved);
    offered.into_iter().filter_map(|drive| drive.id).collect()
}

#[test]
fn a_free_drive_is_offered_with_its_files() {
    let found = offered(&disks(&[whole("sdb", "aa", "null")]), &BTreeSet::new());
    let shown = serde_json::to_string(&found).unwrap();
    assert_eq!(
        shown,
        r#"[{"id":"aa","name":"Old Disk","filesystem":"ext4","bytes":64,"model":"Old Disk","usable":true,"reason":null}]"#
    );
    let chosen = choose(
        &disks(&[whole("sdb", "aa", "null")]),
        &BTreeSet::new(),
        "aa",
    );
    assert_eq!(chosen.unwrap().device, "/dev/sdb1");
}

#[test]
fn a_drive_that_the_server_uses_is_never_offered() {
    let free = whole("sdb", "aa", "null");
    let system = whole("sda", "bb", r#""/persist""#);
    assert_eq!(names(&[free.clone(), system], &[]), ["aa"]);
    // A second drive of the system: lsblk shows no mount on it.
    let system = whole("sda", "aa", r#""/persist""#);
    assert_eq!(names(&[free.clone(), system], &[]), NONE);
    assert!(
        names(std::slice::from_ref(&free), &["aa"]).is_empty(),
        "a volume or a backup"
    );
    // The mounted part has no identifier, and the drive holds another part.
    let start = block("sda2", "part", (r#""vfat""#, ""), r#""/boot""#);
    let start = start.replace(r#""uuid":"""#, r#""uuid":null"#);
    let part = block("sda1", "part", (r#""ext4""#, "cc"), "null");
    let system = with(&block("sda", "disk", ("null", ""), "null"), &[part, start]);
    assert_eq!(names(&[system], &[]), NONE);
    let labeled = free.replace(r#""label":null"#, r#""label":"ANIMA_OS""#);
    assert_eq!(names(std::slice::from_ref(&labeled), &[]), NONE);
    let chosen = choose(&disks(&[free]), &["aa".to_owned()].into(), "aa");
    assert_eq!(chosen.unwrap_err().code(), "not_found");
}

#[test]
fn a_drive_that_cannot_be_read_says_why() {
    let reason = |disk: String| {
        let found = offered(&disks(&[disk]), &BTreeSet::new());
        assert!(found.iter().all(|drive| !drive.usable));
        found[0].reason.unwrap()
    };
    let locked = block("sdb", "disk", (r#""crypto_LUKS""#, "aa"), "null");
    assert!(reason(locked).contains("encrypted"));
    let apple = block("sdb", "disk", (r#""apfs""#, "aa"), "null");
    assert!(reason(apple).contains("format"));
    let blank = block("sdb", "disk", ("null", ""), "null");
    assert!(reason(blank).contains("no files"));
}

#[test]
fn two_drives_with_one_identifier_cannot_be_told_apart() {
    let twins = [whole("sdb", "aa", "null"), whole("sdc", "aa", "null")];
    let found = offered(&disks(&twins), &BTreeSet::new());
    assert_eq!((found.len(), found[0].usable), (1, false));
}

#[test]
fn the_records_of_volumes_and_backups_are_read_and_damage_offers_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let (volumes, backup) = (folder.path().join("v"), folder.path().join("b"));
    assert!(reserved_in(&volumes, &backup).unwrap().is_empty());
    let uuid = "0199a0b1-1111-7aaa-8bbb-000000000001";
    std::fs::write(&volumes, format!(r#"[{{"uuid":"{uuid}","model":null}}]"#)).unwrap();
    let config = r#"{"version":1,"at":"03:00:00","places":[{"id":1,"fileSystem":"aa"}],"forgotten":[{"fileSystem":"bb"}]}"#;
    std::fs::write(&backup, config).unwrap();
    let found = reserved_in(&volumes, &backup).unwrap();
    assert_eq!(found, [uuid, "aa", "bb"].map(str::to_owned).into());
    std::fs::write(&backup, "{").unwrap();
    assert!(reserved_in(&volumes, &backup).is_err());
}
