//! The processor fit of HOST-064 (task H315): each image of the Compose file that an install
//! takes on a machine needs a build for the processor of the machine.

use catalogue::gpu::Backend;
use daemon_core::inventory::Architecture::{Aarch64, X86_64};

use super::super::{Listed, Refusal, entry, platform::Code, platform::fit};

const BOTH: [&str; 2] = ["linux/amd64", "linux/arm64"];
const AMD64: [&str; 1] = ["linux/amd64"];
const SERVICES: [&str; 4] = [
    "immich-server",
    "immich-machine-learning",
    "redis",
    "database",
];

/// Immich, with `plain` for each image of `compose.yaml` and `gpu` for each image that only its
/// GPU forms use, so that no test reads the registry of the day.
fn immich(plain: &[&str], gpu: &[&str]) -> Listed {
    let mut listed = entry("immich").expect("listed").clone();
    let compose = listed.compose.clone();
    for image in &mut listed.entry.anima.images {
        let platforms = if compose.contains(&image.image) {
            plain
        } else {
            gpu
        };
        image.platforms = platforms
            .iter()
            .map(|&platform| platform.to_owned())
            .collect();
    }
    listed
}

#[test]
fn h315_an_entry_with_only_amd64_images_is_not_for_an_arm64_machine() {
    let listed = immich(&AMD64, &BOTH);
    let arm = fit(&listed, None, Some(Aarch64));
    assert_eq!(arm.code, Code::NotForThisProcessor);
    assert_eq!(
        (arm.platform, arm.file),
        (Some("linux/arm64"), "compose.yaml")
    );
    assert_eq!(
        arm.services, SERVICES,
        "each service, in the order of the file"
    );
    assert_eq!(arm.refusal(), Some(Refusal::NotForThisProcessor));
    assert!(arm.code.text().starts_with("Not for this processor"));
    assert!(
        Refusal::NotForThisProcessor
            .reason()
            .starts_with("Not for this processor")
    );
    let amd = fit(&listed, None, Some(X86_64));
    assert_eq!((amd.code, amd.platform), (Code::Fits, Some("linux/amd64")));
    assert!(amd.services.is_empty() && amd.refusal().is_none());
}

#[test]
fn h315_a_multi_arch_entry_fits_both_processors() {
    let listed = immich(&BOTH, &BOTH);
    for architecture in [Aarch64, X86_64] {
        let found = fit(&listed, None, Some(architecture));
        assert_eq!(found.code, Code::Fits, "{architecture:?}");
        assert_eq!(found.refusal(), None);
    }
}

#[test]
fn h315_an_unknown_processor_is_unknown_and_never_a_refusal() {
    let listed = immich(&AMD64, &AMD64);
    let found = fit(&listed, Some(Backend::Cuda), None);
    assert_eq!(
        (found.code, found.platform, found.file),
        (Code::Unknown, None, "compose.cuda.yaml")
    );
    assert!(found.services.is_empty() && found.refusal().is_none());
    assert_eq!(
        found.code.text(),
        "The processor of the machine is not read."
    );
    let unread = fit(&immich(&[], &[]), None, Some(Aarch64));
    assert_eq!(
        unread.code,
        Code::Unknown,
        "an image that names no platform"
    );
    assert!(unread.refusal().is_none());
}

#[test]
fn h315_a_gpu_form_with_an_amd64_image_is_not_for_an_arm64_machine() {
    let listed = immich(&BOTH, &AMD64);
    assert_eq!(fit(&listed, None, Some(Aarch64)).code, Code::Fits);
    let cuda = fit(&listed, Some(Backend::Cuda), Some(Aarch64));
    assert_eq!(cuda.code, Code::NotForThisProcessor);
    assert_eq!(
        (cuda.file, cuda.services.as_slice()),
        (
            "compose.cuda.yaml",
            ["immich-machine-learning".to_owned()].as_slice()
        )
    );
    assert_eq!(cuda.refusal(), Some(Refusal::NotForThisProcessor));
    let amd = fit(&listed, Some(Backend::Rocm), Some(X86_64));
    assert_eq!((amd.code, amd.file), (Code::Fits, "compose.rocm.yaml"));
}

#[test]
fn h315_linux_arm64_v8_is_linux_arm64_and_no_other_arm_counts() {
    let alias = immich(&["linux/amd64", "linux/arm64/v8"], &BOTH);
    assert_eq!(fit(&alias, None, Some(Aarch64)).code, Code::Fits);
    let only_v8 = immich(&["linux/arm64/v8"], &BOTH);
    assert_eq!(
        fit(&only_v8, None, Some(X86_64)).code,
        Code::NotForThisProcessor
    );
    let thirty_two = immich(&["linux/amd64", "linux/arm/v7"], &BOTH);
    assert_eq!(
        fit(&thirty_two, None, Some(Aarch64)).code,
        Code::NotForThisProcessor
    );
}
