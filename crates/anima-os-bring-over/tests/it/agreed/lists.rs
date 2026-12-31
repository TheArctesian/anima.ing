//! The answers have a limit, and the program at the other side refuses a longer one.
use std::{fs, os::unix::fs::symlink};

use serde_json::json;

use crate::world::{World, request};

const LIMIT: usize = 1 << 20;

#[test]
fn many_jobs_with_long_paths_stay_below_the_limit() {
    let world = World::new();
    // Each of these needs two bytes in the answer, and a control character six.
    let part = "\"".repeat(250);
    let deep = [&*part; 15].join("/");
    let folder = world.path("source/share/photos");
    fs::create_dir_all(&folder).unwrap();
    let mut here = fs::File::open(&folder).unwrap();
    for _ in 0..15 {
        rustix::fs::mkdirat(&here, &*part, 0o700.into()).unwrap();
        let flags = rustix::fs::OFlags::RDONLY;
        here = rustix::fs::openat(&here, &*part, flags, 0o700.into())
            .unwrap()
            .into();
    }
    for number in 0..120 {
        rustix::fs::symlinkat("/etc", &here, format!("{}{number}", "\u{1}".repeat(200))).unwrap();
    }
    assert!(deep.len() > 3700);
    let jobs: Vec<_> = (0..16).map(|_| world.ready(&["share/photos"])).collect();
    let answer = world.ask("status", &json!({})).unwrap();
    let size = answer.to_string().len();
    assert!(size < LIMIT * 3 / 4, "{size}");
    assert_eq!(answer["jobs"].as_array().unwrap().len(), 16);
    for job in jobs {
        let job = world.job(job);
        assert_eq!(
            (&job["cut"], &job["check"]["leftCount"]),
            (&json!(true), &json!(120))
        );
    }
}

#[test]
fn a_short_list_is_whole_and_a_long_one_says_that_it_is_cut() {
    let world = World::new();
    for number in 0..100 {
        let folder = world.path("source/share/photos");
        fs::create_dir_all(&folder).unwrap();
        symlink("/etc", folder.join(number.to_string())).unwrap();
    }
    let cut = |world: &World| {
        let job = world.job(world.ready(&["share/photos"]));
        let shown = job["check"]["left"].as_array().unwrap().len();
        (job["cut"] == true, shown, job["check"]["leftCount"].clone())
    };
    assert_eq!(cut(&world), (false, 100, json!(100)));
    symlink("/etc", world.path("source/share/photos/one more")).unwrap();
    assert_eq!(cut(&world), (true, 100, json!(101)));
}

#[test]
fn folders_whose_name_is_no_text_are_counted() {
    use std::os::unix::ffi::OsStringExt as _;
    let world = World::new();
    world.write("source/share/good/a", "x");
    world.write("source/share/a file", "x");
    for bad in [vec![b'a', 0xff], vec![b'b', 0xff]] {
        let name = std::ffi::OsString::from_vec(bad);
        fs::create_dir(world.path("source/share").join(name)).unwrap();
    }
    let mut asked = request(&["share"]);
    asked = json!({ "source": asked["source"], "path": "share" });
    let page = world.ask("browse", &asked).unwrap();
    assert_eq!(
        (
            &page["unreadable"],
            page["entries"].as_array().unwrap().len()
        ),
        (&json!(2), 1)
    );
}
