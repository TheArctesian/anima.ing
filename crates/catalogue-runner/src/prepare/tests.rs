use anima_applications::settings::Machine;

use super::{Mounted, Place, prepared};
use crate::report::NotRun;

const MACHINE: Machine = Machine {
    memory_bytes: 16 << 30,
    processors: 4,
    free_disk_bytes: 0,
    device_groups: Vec::new(),
};

fn of(name: &str) -> super::Prepared {
    let recipe = shipped(name);
    prepared(&recipe, ("anima-test", "/binds"), &MACHINE).unwrap_or_else(|_| panic!("{name}"))
}

fn shipped(name: &str) -> catalogue::Recipe {
    catalogue::shipped()
        .into_iter()
        .find(|recipe| recipe.folder == name)
        .expect("a shipped entry")
}

#[test]
fn host_047_each_listed_entry_has_a_final_form_and_a_service_to_test() {
    let listed = catalogue::shipped()
        .into_iter()
        .filter(|recipe| catalogue::check(recipe).is_empty());
    for recipe in listed {
        let ready = prepared(&recipe, ("anima-test", "/binds"), &MACHINE);
        let Ok(ready) = ready else {
            panic!("{} is not ready for a test", recipe.folder);
        };
        let test = &ready.entry.anima.test;
        assert!(
            ready.images.iter().any(|(name, _)| *name == test.service),
            "{}",
            recipe.folder
        );
    }
}

#[test]
fn host_047_an_http_test_uses_the_published_port_and_a_tcp_test_the_container() {
    let web = of("vaultwarden");
    assert_eq!(
        web.place,
        Place::Machine("127.0.0.1:8222".parse().expect("an address"))
    );
    assert_eq!(of("jellyfin").place, Place::Container);
}

#[test]
fn host_047_each_volume_of_files_gets_a_file() {
    let names: Vec<Mounted> = of("jellyfin").marked;
    let targets: Vec<&str> = names.iter().map(|one| one.target.as_str()).collect();
    assert_eq!(targets, ["/config", "/data/tvshows", "/data/movies"]);
}

#[test]
fn host_047_a_recipe_that_the_static_test_refuses_is_not_run() {
    let mut recipe = shipped("vaultwarden");
    recipe.compose = recipe
        .compose
        .map(|text| text.replace("published: 8222", "published: 8443"));
    let refused = prepared(&recipe, ("anima-test", "/binds"), &MACHINE);
    assert_eq!(refused.err(), Some(NotRun::RecipeRefused));
}

#[test]
fn host_047_an_entry_whose_last_test_failed_is_tested_again() {
    let mut recipe = shipped("vaultwarden");
    recipe.entry = recipe.entry.map(|text| {
        text.replace(
            "\"result\": \"not-tested\"",
            "\"result\": \"failed\", \"date\": \"2026-12-01\"",
        )
    });
    assert!(prepared(&recipe, ("anima-test", "/binds"), &MACHINE).is_ok());
}
