//! The facts of each `Profile` agree with its NixOS module in `os/profiles/` (AOS-051): the hub
//! lists the profiles from these facts, so a module that changes alone fails here.

use std::{fs, path::PathBuf};

use super::Profile;

fn module_text(file: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../os/profiles")
        .join(file);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The words of the first Nix list after `key`, without quotes and without the `pkgs.` prefix;
/// `None` when the text has no `key` or the list is not closed.
fn list_after(text: &str, key: &str) -> Option<Vec<String>> {
    let rest = &text[text.find(key)? + key.len()..];
    let open = rest.find('[')?;
    let close = open + rest[open..].find(']')?;
    let words = rest[open + 1..close].split_whitespace();
    Some(
        words
            .map(|word| {
                word.trim_matches('"')
                    .trim_start_matches("pkgs.")
                    .to_owned()
            })
            .collect(),
    )
}

fn names(profiles: &[&str]) -> Vec<String> {
    profiles.iter().map(|&name| name.to_owned()).collect()
}

#[test]
fn the_list_of_profiles_names_each_profile_once_in_order() {
    let default = module_text("default.nix");
    let all: Vec<&str> = Profile::ALL.iter().map(|profile| profile.name()).collect();
    assert_eq!(list_after(&default, "names ="), Some(names(&all)));
    for name in all {
        assert!(
            default.contains(&format!("{name} = ./{name}.nix;")),
            "modules has no {name}"
        );
    }
}

#[test]
fn each_module_names_its_profile_its_vendor_and_its_firmware() {
    for profile in Profile::ALL {
        let module = module_text(&format!("{}.nix", profile.name()));
        assert_eq!(
            list_after(&module, "anima.hardwareProfiles ="),
            Some(names(&[profile.name()])),
            "{profile:?}"
        );
        let header = module.lines().next().unwrap_or_default();
        assert!(
            header.contains(&format!("PCI vendor {:#06x}", profile.vendor())),
            "{profile:?}: {header}"
        );
        assert_eq!(
            list_after(&module, "trees ="),
            Some(names(profile.firmware())),
            "{profile:?}"
        );
        let packages = list_after(&module, "hardware.graphics.extraPackages =").unwrap_or_default();
        assert_eq!(packages, names(profile.graphics_packages()), "{profile:?}");
    }
}

#[test]
fn a_list_is_read_only_when_it_is_closed() {
    assert_eq!(
        list_after("trees = [ \"a\" \"b\" ];", "trees ="),
        Some(names(&["a", "b"]))
    );
    assert_eq!(list_after("x = [ pkgs.y ]", "x ="), Some(names(&["y"])));
    assert_eq!(list_after("trees = [ \"a\"", "trees ="), None);
    assert_eq!(list_after("other = [ ]", "trees ="), None);
}
