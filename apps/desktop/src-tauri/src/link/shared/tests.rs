use super::*;

fn enrolled_at(path: &Path, port: u16) {
    fs::create_dir_all(path).unwrap();
    fs::write(path.join("device.json"), b"fixture").unwrap();
    folder::write_port(path, port).unwrap();
}

#[test]
fn either_build_reuses_stable_without_copying_any_credentials() {
    let temp = tempfile::tempdir().unwrap();
    let stable = temp.path().join("stable/link");
    let nightly = temp.path().join("nightly");
    enrolled_at(&stable.join("device"), 41000);
    assert_eq!(choose(&stable, &nightly).unwrap(), Channel::Stable);
    assert!(!nightly.exists());
    assert_eq!(folder::read_port(&stable.join("device")), Some(41000));
    fs::create_dir_all(nightly.join("link/device")).unwrap();
    assert_eq!(choose(&stable, &nightly).unwrap(), Channel::Stable);
}

#[test]
fn nightly_wins_without_erasing_stable_and_leave_never_reactivates_stable() {
    let temp = tempfile::tempdir().unwrap();
    let stable = temp.path().join("stable/link");
    let nightly = temp.path().join("nightly");
    enrolled_at(&stable.join("device"), 41000);
    let folders = LinkFolders::below(&nightly);
    enrolled_at(&folders.device, 42000);
    assert_eq!(choose(&stable, &nightly).unwrap(), Channel::Nightly);
    folders.remove().unwrap();
    assert_eq!(choose(&stable, &nightly).unwrap(), Channel::Nightly);
    assert_eq!(
        fs::read(stable.join("device/device.json")).unwrap(),
        b"fixture"
    );
}

#[test]
fn interrupted_nightly_swap_is_recovered_under_its_original_identity() {
    let temp = tempfile::tempdir().unwrap();
    let nightly = temp.path().join("nightly");
    let folders = LinkFolders::below(&nightly);
    enrolled_at(&folders.device.with_file_name("device.old"), 42000);
    assert_eq!(choose(temp.path(), &nightly).unwrap(), Channel::Nightly);
    folders.recover().unwrap();
    assert_eq!(folder::read_port(&folders.device), Some(42000));
}

#[test]
fn nightly_preempts_stable_only_after_release_and_stable_resumes_on_exit() {
    let temp = tempfile::tempdir().unwrap();
    let mut stable = Election::new(temp.path().to_owned(), Channel::Stable).unwrap();
    assert!(stable.take().unwrap());
    let mut nightly = Election::new(temp.path().to_owned(), Channel::Nightly).unwrap();
    assert!(!stable.preferred().unwrap());
    assert!(!nightly.take().unwrap());
    stable.controller = None;
    assert!(nightly.take().unwrap());
    assert!(!stable.take().unwrap());
    drop(nightly);
    assert!(stable.take().unwrap());
}

#[test]
fn stable_starting_second_cannot_take_a_nightly_link_or_race_a_join() {
    let temp = tempfile::tempdir().unwrap();
    let mut nightly = Election::new(temp.path().to_owned(), Channel::Nightly).unwrap();
    let mut stable = Election::new(temp.path().to_owned(), Channel::Stable).unwrap();
    assert!(!stable.take().unwrap());
    assert!(nightly.take().unwrap());
    let change = temp.path().join("change.lock");
    let join = acquire(&change).unwrap().unwrap();
    assert!(acquire(&change).unwrap().is_none());
    drop(join);
    assert!(acquire(&change).unwrap().is_some());
}

#[cfg(unix)]
#[test]
fn a_symlink_cannot_redirect_identity_selection_or_a_lock() {
    let temp = tempfile::tempdir().unwrap();
    let nightly = temp.path().join("nightly");
    enrolled_at(&nightly.join("actual"), 41000);
    fs::create_dir_all(nightly.join("link")).unwrap();
    std::os::unix::fs::symlink(nightly.join("actual"), nightly.join("link/device")).unwrap();
    assert_eq!(choose(temp.path(), &nightly).unwrap(), Channel::Stable);
    let lock = temp.path().join("controller.lock");
    std::os::unix::fs::symlink(nightly.join("actual/device.json"), &lock).unwrap();
    assert!(acquire(&lock).is_err());
}

#[cfg(all(unix, debug_assertions))]
mod processes {
    use super::*;
    use crate::link::tests::runs::{free_port, ready_then_wait, stand_in};
    use std::{
        process::{Child, Command, Stdio},
        time::{Duration, Instant},
    };

    const CHANNEL: &str = "ANIMA_TEST_LINK_CHANNEL";

    #[test]
    fn desktop_fixture() {
        let Ok(name) = std::env::var(CHANNEL) else {
            return;
        };
        user_folders::remember_channel(&name);
        let device = Arc::new(DeviceLink::default());
        start(&device, || {}).unwrap();
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).unwrap();
        shutdown(&device);
    }

    fn desktop(home: &Path, name: &str) -> Child {
        let bin = home.join(name);
        fs::create_dir(&bin).unwrap();
        let body = format!(
            r#"
if [ "$1" = ctl ]; then
  test -f "$3/owner" || exit 1
  printf '{{"role":"device","local":"127.0.0.1:%s"}}' "$(cat "$3/anima-port")"
  exit 0
fi
mkdir "$3/active" || {{ touch "$3/overlap"; exit 1; }}
echo {name} > "$3/owner"
{}
rm "$3/owner"
rmdir "$3/active"
"#,
            ready_then_wait()
        );
        stand_in(&bin, &body);
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "link::shared::tests::processes::desktop_fixture"])
            .env_clear()
            .env("HOME", home)
            .env("ANIMA_DEV_PROGRAMS", bin)
            .env(CHANNEL, name)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap()
    }

    fn wait_for(folder: &Path, name: &str) {
        let end = Instant::now() + Duration::from_secs(18);
        while !fs::read_to_string(folder.join("owner")).is_ok_and(|s| s.trim() == name) {
            assert!(Instant::now() < end, "waiting for {name}");
            thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn two_desktop_processes_hand_off_one_foreground_link_and_restore_it() {
        let temp = tempfile::tempdir().unwrap();
        let app = user_folders::application(
            cfg!(target_os = "macos"),
            temp.path(),
            None,
            Channel::Stable,
        );
        let folder = LinkFolders::below(&app).device;
        let port = free_port();
        enrolled_at(&folder, port);
        let mut stable = desktop(temp.path(), "stable");
        wait_for(&folder, "stable");
        let mut nightly = desktop(temp.path(), "app.nightly");
        wait_for(&folder, "app.nightly");
        drop(nightly.stdin.take());
        assert!(nightly.wait().unwrap().success());
        wait_for(&folder, "stable");
        drop(stable.stdin.take());
        assert!(stable.wait().unwrap().success());
        assert!(!folder.join("overlap").exists());
        assert_eq!(folder::read_port(&folder), Some(port));
        assert_eq!(fs::read(folder.join("device.json")).unwrap(), b"fixture");
    }
}
