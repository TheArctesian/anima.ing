//! The signed releases of a VM run of the bootstrap. The keys that the bootstrap trusts are those
//! of the second unit (`update::verify`, R-900 item 1); its tests and
//! `deploy/test/daemon-test-key.test.ts` prove them and the test key of R-900 item 2.

/// Writes the signed releases of a VM run (`docs/research/updates/u28-bootstrap.md`): one key for
/// the run, never stored, and one release folder for each program in `U28_PROGRAMS`
/// (`<name>=<file>` separated by commas). The public half goes to `<folder>/public.key`, for the
/// build with `--features test-release-key`. Run by hand only:
/// `U28_FIXTURE=<folder> U28_PROGRAMS=good=<file>,crash=<file> cargo test -p anima-daemon u28_vm_fixture -- --ignored`
#[test]
#[ignore = "writes the fixture of a VM run; run by hand"]
fn u28_vm_fixture() {
    let folder = std::path::PathBuf::from(std::env::var("U28_FIXTURE").unwrap());
    let (key, public) = super::key_pair();
    for entry in std::env::var("U28_PROGRAMS").unwrap().split(',') {
        let (name, file) = entry.split_once('=').unwrap();
        let program = std::fs::read(file).unwrap();
        super::release(&folder.join(name), &key, &program);
    }
    std::fs::write(folder.join("public.key"), public).unwrap();
}
