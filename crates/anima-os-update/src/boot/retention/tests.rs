use super::{asset_name, stale_assets, stale_generations};

fn system(hash: char, name: &str) -> String {
    format!(
        "/nix/store/{}-nixos-system-anima-{name}",
        hash.to_string().repeat(32)
    )
}

fn entry(system: &str) -> String {
    let folder = asset_name(system).unwrap();
    format!(
        "title Anima OS\nsort-key zz-anima\nversion 1\nlinux /EFI/anima/{folder}/kernel\ninitrd /EFI/anima/{folder}/initrd\noptions init={system}/init quiet\n"
    )
}

fn folder(hash: char) -> String {
    hash.to_string().repeat(32)
}

#[test]
fn after_several_updates_only_the_kernels_that_an_entry_or_a_kept_system_needs_remain() {
    let (previous, booted, staged) = (system('b', "B"), system('c', "C"), system('d', "D"));
    let folders = ['a', 'b', 'c', 'd', 'e'].map(folder).to_vec();
    let entries = [entry(&previous), entry(&staged)];
    let stale = stale_assets(&folders, &entries, &[&booted]);
    assert_eq!(stale, [folder('a'), folder('e')]);
}

#[test]
fn a_folder_that_is_not_a_store_hash_is_never_removed() {
    let folders = vec![
        "keep-me".to_owned(),
        "A".repeat(32),
        "a".repeat(31),
        "../".to_owned() + &"a".repeat(29),
    ];
    assert_eq!(stale_assets(&folders, &[], &[]), [] as [&str; 0]);
}

#[test]
fn an_entry_with_a_boot_counter_or_a_foreign_kernel_still_protects_its_folder() {
    let counted = entry(&system('f', "F")).replace("version 1", "version 2");
    let foreign = "linux /EFI/nixos/abc-linux-bzImage.efi\noptions init=/nix/store/x/init\n";
    let folders = vec![folder('f'), folder('g')];
    let entries = [counted, foreign.to_owned()];
    assert_eq!(stale_assets(&folders, &entries, &[]), [folder('g')]);
}

#[test]
fn generations_of_the_booted_staged_rollback_and_installer_systems_are_kept() {
    let installer = system('a', "Installed");
    let (previous, booted, staged) = (system('b', "B"), system('c', "C"), system('d', "D"));
    let old = system('e', "Old");
    let generations = vec![
        ("system-1-link".to_owned(), installer.clone()),
        ("system-2-link".to_owned(), old.clone()),
        ("system-3-link".to_owned(), previous.clone()),
        ("system-4-link".to_owned(), old),
        ("system-5-link".to_owned(), booted.clone()),
        ("system-6-link".to_owned(), staged.clone()),
        ("system".to_owned(), staged.clone()),
        ("system-x-link".to_owned(), system('9', "Unknown")),
    ];
    let nixos_entry = format!("linux /EFI/nixos/k.efi\noptions init={installer}/init\n");
    let entries = [entry(&previous), entry(&staged), nixos_entry];
    let stale = stale_generations(&generations, "system-6-link", &entries, &[&booted]);
    assert_eq!(stale, ["system-2-link", "system-4-link"]);
}

#[test]
fn the_selected_generation_is_never_removed_even_when_nothing_else_names_it() {
    let generations = vec![("system-7-link".to_owned(), system('e', "Lone"))];
    assert_eq!(
        stale_generations(&generations, "system-7-link", &[], &[]),
        [] as [&str; 0]
    );
}
