//! The list of the catalogue in the hub and the refusal of the install (task H38), and the list
//! of the hardware profiles (AOS-051).

mod deprecated;
mod form;

use catalogue::{
    Recipe,
    entry::{Kind, MachineTest, Mark, Protocol},
};

use super::{
    Ask, EntryKind, Refusal, entries, entry,
    environment::environment_file,
    install,
    listing::listed,
    model::Tier,
    profiles::{HardwareProfile, NOTICE, hardware_profiles, pci_vendor},
};

fn person_with_digest(listed: &super::Listed) -> Ask<'_> {
    Ask {
        in_browser: true,
        digest: listed.image_digests().first().copied(),
    }
}

fn ids(found: &[super::Listed]) -> Vec<&str> {
    found
        .iter()
        .map(|listed| listed.entry.id.as_str())
        .collect()
}

#[test]
fn h38_the_hub_lists_each_shipped_recipe_that_passes_the_static_test() {
    // Pi-hole is refused by the static test (port 53, OD-HOST-45).
    let mut expected: Vec<String> = catalogue::shipped()
        .into_iter()
        .map(|recipe| recipe.folder)
        .filter(|folder| folder != "pihole")
        .collect();
    expected.sort();
    assert_eq!(ids(entries()), expected);
    assert!(entry("pihole").is_none());
    let postgresql = entry("postgresql").expect("listed");
    assert_eq!(
        EntryKind::from(postgresql.entry.anima.kind),
        EntryKind::Database
    );
    assert_eq!(postgresql.machine_test_day(), None);
}

#[test]
fn h38_a_recipe_with_a_finding_is_not_listed() {
    let mut recipes = catalogue::shipped();
    // A recipe that parses and has a compose file, so only the static test can refuse it: the
    // compose file of Pi-hole publishes port 53.
    let port_53 = recipes
        .iter()
        .find(|recipe| recipe.folder == "pihole")
        .and_then(|recipe| recipe.compose.clone())
        .expect("shipped");
    let broken = recipes
        .iter_mut()
        .find(|recipe| recipe.folder == "gitea")
        .expect("shipped");
    broken.compose = Some(port_53);
    recipes.push(Recipe {
        folder: "unreadable".to_owned(),
        entry: Some("{".to_owned()),
        ..Recipe::default()
    });
    let found = listed(recipes);
    assert!(!ids(&found).contains(&"gitea"), "{:?}", ids(&found));
    assert!(!ids(&found).contains(&"unreadable"));
    assert!(ids(&found).contains(&"vaultwarden"));
}

#[test]
fn h38_the_description_gives_the_names_of_the_variables_and_never_a_value() {
    let dawarich = entry("dawarich").expect("listed");
    assert_eq!(
        dawarich.variables,
        [
            "DATABASE_PASSWORD",
            "SECRET_KEY_BASE",
            "APPLICATION_HOSTS",
            "TIME_ZONE"
        ]
    );
    assert!(dawarich.compose.starts_with("services:"));
    for listed in entries() {
        assert!(
            listed.variables.iter().all(|name| !name.contains('=')),
            "{}",
            listed.entry.id
        );
    }
}

#[test]
fn h60_an_entry_with_no_refusal_is_installed_and_a_database_waits_for_task_h6() {
    for listed in entries() {
        let anima = &listed.entry.anima;
        let database = anima.kind == Kind::Database || anima.database.is_some();
        let answer = install(Some(listed), person_with_digest(listed));
        assert_eq!(
            answer.refusal,
            database.then_some(Refusal::InstallNotBuilt),
            "{}",
            listed.entry.id
        );
        assert!(!answer.needs_open_to_network);
    }
    assert!(
        entries()
            .iter()
            .any(|listed| listed.entry.anima.kind == Kind::Database)
    );
    assert_eq!(
        install(None, Ask::default()).refusal,
        Some(Refusal::NotListed)
    );
    assert!(Refusal::InstallNotBuilt.reason().contains("task H6"));
}

#[test]
fn r_247_an_entry_with_the_socket_of_the_engine_is_never_installable() {
    let mut listed = entry("uptime-kuma").expect("listed").clone();
    listed.entry.anima.marks = vec![Mark::EngineSocket];
    assert_eq!(
        install(Some(&listed), person_with_digest(&listed)).refusal,
        Some(Refusal::EngineSocket)
    );
}

#[test]
fn r_229_an_entry_with_a_port_on_the_network_needs_open_to_the_network() {
    let mut listed = entry("uptime-kuma").expect("listed").clone();
    listed.entry.anima.marks = vec![Mark::NetworkPort {
        port: 3001,
        protocols: vec![Protocol::Tcp],
    }];
    let answer = install(Some(&listed), person_with_digest(&listed));
    assert!(answer.needs_open_to_network);
    assert_eq!(answer.refusal, None);
}

#[test]
fn od_host_54_a_shell_is_installed_only_by_a_person_in_the_app_in_a_browser() {
    let shell = entry("code-server").expect("listed");
    let by_key = Ask {
        in_browser: false,
        digest: shell.image_digests().first().copied(),
    };
    assert_eq!(
        install(Some(shell), by_key).refusal,
        Some(Refusal::ShellNeedsPerson)
    );
    assert_eq!(
        install(Some(shell), person_with_digest(shell)).refusal,
        None
    );
    let application = entry("vaultwarden").expect("listed");
    let by_key = Ask {
        in_browser: false,
        digest: None,
    };
    assert_eq!(install(Some(application), by_key).refusal, None);
}

#[test]
fn od_host_50_a_generated_entry_needs_the_digest_of_its_image() {
    let generated = entry("radarr").expect("listed");
    assert_eq!(generated.tier_of_origin(), Tier::Generated);
    assert_eq!(
        entry("vaultwarden").expect("listed").tier_of_origin(),
        Tier::Tested
    );
    let digest = generated.image_digests()[0];
    assert!(digest.starts_with("sha256:"), "{digest}");
    for named in [
        None,
        Some("sha256:0"),
        Some(entry("sonarr").expect("listed").image_digests()[0]),
    ] {
        let ask = Ask {
            in_browser: true,
            digest: named,
        };
        assert_eq!(
            install(Some(generated), ask).refusal,
            Some(Refusal::GeneratedNeedsDigest),
            "{named:?}"
        );
    }
}

#[test]
fn sf_revlsform_a_generated_entry_from_outside_the_browser_needs_a_test_with_its_image() {
    let mut generated = entry("radarr").expect("listed").clone();
    let digest = generated.image_digests()[0].to_owned();
    let by_key = Ask {
        in_browser: false,
        digest: Some(&digest),
    };
    assert_eq!(
        install(Some(&generated), by_key).refusal,
        Some(Refusal::GeneratedNotTested)
    );
    generated.entry.anima.last_test = MachineTest::Passed {
        date: "2026-11-21".to_owned(),
        digests: vec![format!("sha256:{}", "ab".repeat(32))],
    };
    assert_eq!(
        install(Some(&generated), by_key).refusal,
        Some(Refusal::GeneratedNotTested),
        "a pass with an other image does not count"
    );
    generated.entry.anima.last_test = MachineTest::Passed {
        date: "2026-11-21".to_owned(),
        digests: vec![digest.clone()],
    };
    assert_eq!(install(Some(&generated), by_key).refusal, None);
    let no_digest = Ask {
        in_browser: false,
        digest: None,
    };
    assert_eq!(
        install(Some(&generated), no_digest).refusal,
        Some(Refusal::GeneratedNeedsDigest)
    );
}

fn counter() -> impl FnMut(&str) -> String {
    let mut next = 0;
    move |_| {
        next += 1;
        format!("value{next}")
    }
}

#[test]
fn h60_each_generated_variable_gets_a_new_value_and_the_rest_stays() {
    let example = "# The address.\nDOMAIN=http://localhost:8222\nSECRET=\n";
    let generated = vec!["SECRET".to_owned(), "PASSWORD".to_owned()];
    assert_eq!(
        environment_file(example, &generated, counter()),
        "# The address.\nDOMAIN=http://localhost:8222\nSECRET=value1\nPASSWORD=value2\n"
    );
}

#[test]
fn h60_each_installable_entry_passes_the_compose_rules_of_a_managed_apply() {
    for listed in entries() {
        if install(Some(listed), person_with_digest(listed))
            .refusal
            .is_some()
        {
            continue;
        }
        let generated = &listed.entry.anima.generated;
        let environment = environment_file(&listed.environment, generated, counter());
        assert!(
            compose_rules::check_portable(&listed.compose, &environment).is_ok(),
            "{}",
            listed.entry.id
        );
    }
}

#[test]
fn h60_a_comment_that_names_a_generated_variable_is_kept() {
    let generated = vec!["SECRET".to_owned()];
    assert_eq!(
        environment_file("# SECRET=example\n", &generated, counter()),
        "# SECRET=example\nSECRET=value1\n"
    );
}

#[test]
fn aos_051_the_hub_lists_each_hardware_profile_with_its_facts_in_order() {
    let listed: Vec<_> = hardware_profiles()
        .into_iter()
        .map(|HardwareProfile(profile)| {
            (
                profile.name(),
                profile.vendor_name(),
                pci_vendor(profile),
                profile.firmware(),
                profile.graphics_packages(),
            )
        })
        .collect();
    let none: &[&str] = &[];
    assert_eq!(
        listed,
        [
            (
                "amd",
                "AMD",
                "0x1002".to_owned(),
                &["amdgpu", "radeon"][..],
                none
            ),
            (
                "intel",
                "Intel",
                "0x8086".to_owned(),
                &["i915", "xe"][..],
                &["intel-media-driver"][..]
            ),
            (
                "nvidia",
                "NVIDIA",
                "0x10de".to_owned(),
                &["nvidia"][..],
                none
            ),
        ]
    );
    assert!(NOTICE.starts_with("For Anima OS only."), "{NOTICE}");
}
