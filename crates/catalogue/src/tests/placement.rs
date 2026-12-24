//! The needs of an entry and the licence of its upstream project (HOST-058, HOST-059), and the
//! GPU forms of a recipe (task H280, R-916).

use compose_rules::{Refusal, Rule};
use serde_json::{Value as Json, json};

use super::{COMPOSE, ENTRY, codes, replaced, sound};
use crate::{
    Code, Privilege, Recipe,
    entry::{Entry, Gpu},
    gpu::{Backend, GpuForm},
};

fn with_anima(key: &str, value: Json) -> Recipe {
    let mut entry: Json = serde_json::from_str(ENTRY).unwrap();
    entry["anima"][key] = value;
    Recipe {
        entry: Some(entry.to_string()),
        ..sound()
    }
}

fn entry(recipe: &Recipe) -> Entry {
    serde_json::from_str(recipe.entry.as_deref().unwrap()).unwrap()
}

const LICENCE: &str = "2026-12-18";

#[test]
fn host_058_an_entry_lists_with_needs_or_with_none() {
    assert_eq!(
        entry(&sound()).anima.needs,
        None,
        "no needs is unknown needs"
    );
    let gpu = with_anima(
        "needs",
        json!({"memory_mib": 8192, "disk_gib": 20, "gpu": "required", "gpu_memory_mib": 8192}),
    );
    assert_eq!(codes(&gpu), []);
    let needs = entry(&gpu).anima.needs.unwrap();
    assert_eq!((needs.memory_mib, needs.gpu), (8192, Gpu::Required));
    let plain = with_anima("needs", json!({"memory_mib": 2048}));
    assert_eq!(codes(&plain), []);
    let plain = entry(&plain).anima.needs.unwrap();
    assert_eq!((plain.disk_gib, plain.gpu), (None, Gpu::None));
}

#[test]
fn host_058_needs_refuse_a_zero_and_video_memory_with_no_graphics_processor() {
    for needs in [
        json!({"memory_mib": 0, "disk_gib": 2}),
        json!({"memory_mib": 512, "disk_gib": 0}),
        json!({"memory_mib": 512, "disk_gib": 2, "gpu_memory_mib": 4096}),
        json!({"memory_mib": 512, "disk_gib": 2, "gpu": "optional", "gpu_memory_mib": 0}),
    ] {
        assert_eq!(
            codes(&with_anima("needs", needs.clone())),
            [Code::PlacementNotDescribed],
            "{needs}"
        );
    }
    let unknown = with_anima("needs", json!({"memory_mib": 512, "disk_gib": 2, "cpu": 4}));
    assert_eq!(codes(&unknown), [Code::EntryNotReadable]);
    let no_memory = with_anima("needs", json!({"disk_gib": 2}));
    assert_eq!(
        codes(&no_memory),
        [Code::EntryNotReadable],
        "memory is the one value it always names"
    );
}

#[test]
fn host_059_paid_hosting_names_a_licence_and_the_day_of_its_read() {
    let allowed = with_anima(
        "paid_hosting",
        json!({"license": "MIT", "allowed": true, "read": LICENCE}),
    );
    assert_eq!(codes(&allowed), []);
    assert!(entry(&allowed).anima.paid_hosting.unwrap().allowed);
    let empty = with_anima(
        "paid_hosting",
        json!({"license": " ", "allowed": false, "read": LICENCE}),
    );
    assert_eq!(codes(&empty), [Code::PlacementNotDescribed]);
    let note = with_anima(
        "paid_hosting",
        json!({"license": "Open WebUI License", "allowed": true, "note": "", "read": LICENCE}),
    );
    assert_eq!(codes(&note), [Code::PlacementNotDescribed]);
    let day = with_anima(
        "paid_hosting",
        json!({"license": "MIT", "allowed": true, "read": "18 December"}),
    );
    assert_eq!(codes(&day), [Code::DateNotPermitted]);
}

#[test]
fn host_058_059_a_generated_entry_gives_neither() {
    let mut generated: Json = serde_json::from_str(ENTRY).unwrap();
    generated["anima"]["origin"] = json!({"from": "linuxserver", "read": LICENCE});
    generated["anima"]["reviewed"] = json!({"state": "not-reviewed"});
    let listed = Recipe {
        entry: Some(generated.to_string()),
        ..sound()
    };
    assert_eq!(codes(&listed), []);
    generated["anima"]["needs"] = json!({"memory_mib": 512, "disk_gib": 2});
    let with_needs = Recipe {
        entry: Some(generated.to_string()),
        ..sound()
    };
    assert_eq!(codes(&with_needs), [Code::PlacementNotDescribed]);
}

const CUDA_IMAGE: &str =
    "example/notes-cuda@sha256:fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

/// The entry with a graphics processor that is optional and the image of its CUDA form.
fn gpu_entry(gpu: &str) -> String {
    let needs = format!(
        r#""needs": {{ "memory_mib": 512, "gpu": "{gpu}" }},
    "generated": ["NOTES_SECRET"],"#
    );
    let images = format!(
        r#"      }},
      {{
        "service": "notes",
        "image": "{CUDA_IMAGE}",
        "tag": "1.2.3-cuda",
        "resolved": "2026-11-20",
        "platforms": ["linux/amd64"]
      }}
    ],"#
    );
    let entry = replaced(ENTRY, r#""generated": ["NOTES_SECRET"],"#, &needs);
    replaced(&entry, "      }\n    ],", &images)
}

fn cuda_form() -> String {
    let image = replaced(
        COMPOSE,
        "example/notes@sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        CUDA_IMAGE,
    );
    replaced(&image, "    cap_drop:\n", "    gpus: all\n    cap_drop:\n")
}

fn with_form(entry: String, compose: String) -> Recipe {
    Recipe {
        entry: Some(entry),
        gpu_forms: vec![GpuForm {
            backend: Backend::Cuda,
            compose,
        }],
        ..sound()
    }
}

#[test]
fn h280_a_gpu_form_with_the_services_and_ports_of_the_recipe_passes() {
    assert_eq!(codes(&with_form(gpu_entry("optional"), cuda_form())), []);
    let rocm = replaced(
        &cuda_form(),
        "    gpus: all\n",
        "    devices: [/dev/kfd, /dev/dri]\n",
    );
    let recipe = Recipe {
        gpu_forms: vec![GpuForm {
            backend: Backend::Rocm,
            compose: rocm,
        }],
        ..with_form(gpu_entry("required"), cuda_form())
    };
    assert_eq!(codes(&recipe), []);
}

#[test]
fn h280_a_gpu_form_needs_the_setting_and_matches_the_recipe() {
    let plain = replaced(&cuda_form(), "    gpus: all\n", "");
    assert_eq!(
        codes(&with_form(gpu_entry("optional"), plain)),
        [Code::GpuFormNotNeeded(Backend::Cuda)]
    );
    let moved = replaced(&cuda_form(), "published: 8080", "published: 8090");
    assert_eq!(
        codes(&with_form(gpu_entry("optional"), moved)),
        [Code::GpuFormNotMatched(Backend::Cuda)]
    );
    assert_eq!(
        codes(&with_form(gpu_entry("none"), cuda_form())),
        [Code::GpuFormNotPermitted]
    );
}

#[test]
fn h280_each_rule_of_a_recipe_applies_to_its_gpu_form() {
    let kept = replaced(&cuda_form(), "    cap_drop:\n      - ALL\n", "");
    assert_eq!(
        codes(&with_form(gpu_entry("optional"), kept)),
        [Code::InGpuForm(
            Backend::Cuda,
            Box::new(Code::PrivilegeNotPermitted(Privilege::CapabilitiesKept))
        )]
    );
    let device = replaced(&cuda_form(), "    gpus: all\n", "    devices: [/dev/sda]\n");
    assert_eq!(
        codes(&with_form(gpu_entry("optional"), device)),
        [
            Code::InGpuForm(
                Backend::Cuda,
                Box::new(Code::ComposeRefused(Refusal::File {
                    rule: Rule::ValueNotPermitted,
                    service: Some(0)
                }))
            ),
            // A refused form uses no image.
            Code::ImageNotUsed
        ]
    );
    let unused = Recipe {
        gpu_forms: Vec::new(),
        ..with_form(gpu_entry("optional"), cuda_form())
    };
    assert_eq!(codes(&unused), [Code::ImageNotUsed]);
}

#[test]
fn h280_the_report_names_the_file_of_the_form() {
    let kept = replaced(&cuda_form(), "    cap_drop:\n      - ALL\n", "");
    let findings = crate::check(&with_form(gpu_entry("optional"), kept));
    assert_eq!(
        findings.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["notes (compose.cuda.yaml): privilege_not_permitted (capabilities_kept)"]
    );
}
