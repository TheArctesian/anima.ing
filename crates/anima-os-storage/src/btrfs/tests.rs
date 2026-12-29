use super::{Errors, Space, parse_members, parse_space, parse_subvolumes, parse_uuid};

#[test]
fn counters_are_kept_for_each_member_also_a_missing_one() {
    let members = parse_members(
        "[/dev/sda2].write_io_errs    1\n[/dev/sda2].read_io_errs     2\n[/dev/sda2].flush_io_errs    3\n[/dev/sda2].corruption_errs  4\n[/dev/sda2].generation_errs  5\n[devid:2].write_io_errs    0\n",
    )
    .expect("counters");
    assert_eq!(
        members["/dev/sda2"],
        Errors {
            read: 2,
            write: 4,
            corruption: 9
        }
    );
    assert!(members.contains_key("devid:2"));
    for unreadable in [
        "",
        "ERROR: not a mounted btrfs",
        "[/dev/sda2].read_io_errs many",
    ] {
        assert!(parse_members(unreadable).is_err());
    }
}

const MIRROR: &str = "Overall:
    Device size:\t\t      2000
    Device missing:\t\t         0
    Used:\t\t\t       500
    Free (estimated):\t\t       700\t(min: 600)
    Data ratio:\t\t\t      2.00
    Metadata ratio:\t\t      2.00

Data,RAID1: Size:400, Used:200 (50.00%)
   /dev/sda2\t 400

Metadata,RAID1: Size:100, Used:50 (50.00%)
";

#[test]
fn a_mirror_counts_once_and_only_when_every_part_of_it_has_two_copies() {
    let whole = parse_space(MIRROR).expect("usage");
    assert_eq!(
        whole,
        Space {
            total: 1000,
            free: 700,
            missing: false,
            mirrored: true
        }
    );
    let half = MIRROR.replace("Metadata,RAID1:", "Metadata,DUP:");
    assert!(!parse_space(&half).expect("usage").mirrored);
    let lost = MIRROR.replace(
        "Device missing:\t\t         0",
        "Device missing:\t\t      1000",
    );
    assert!(parse_space(&lost).expect("usage").missing);
    assert!(parse_space("Overall:\n    Data ratio: 1.00\n").is_none());
}

#[test]
fn subvolumes_need_the_table_that_names_them() {
    let table = "Qgroupid    Referenced    Exclusive   Path \n--------    ----------    ---------   ---- \n0/5              16384        16384   <toplevel>\n0/259          3000         2000   @persist/anima-workspaces/a b\n1/0   1 1 <0 member qgroups>\n";
    let rows = parse_subvolumes(table).expect("subvolumes");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[1].path.as_str(), rows[1].referenced, rows[1].exclusive),
        ("@persist/anima-workspaces/a b", 3000, 2000)
    );
    assert!(parse_subvolumes("qgroupid rfer excl\n0/5 1 1\n").is_none());
}

#[test]
fn a_conversion_that_is_part_done_still_has_a_size_and_is_no_mirror() {
    let half = MIRROR
        .replace("Data ratio:\t\t\t      2.00", "Data ratio:\t\t\t      1.40")
        .replace(
            "Metadata,RAID1",
            "Data,single: Size:300, Used:200 (66%)\n\nMetadata,RAID1",
        );
    let space = parse_space(&half).expect("usage");
    assert_eq!((space.total, space.mirrored), (1428, false));
    assert!(parse_space(&MIRROR.replace("      2.00", "      0.00")).is_none());
}

#[test]
fn the_filesystem_names_itself() {
    let shown = "Label: 'ANIMA_OS'  uuid: 11111111-1111-4111-8111-111111111111\n\tTotal devices 1 FS bytes used 5\n";
    assert_eq!(
        parse_uuid(shown).expect("a UUID").to_string(),
        "11111111-1111-4111-8111-111111111111"
    );
    assert_eq!(parse_uuid(""), None);
}
