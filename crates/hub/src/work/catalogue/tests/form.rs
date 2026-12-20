//! Which Compose file an install takes (task H281, R-916; K10 Section 4, version 0.12).

use catalogue::gpu::Backend;
use daemon_core::{
    hardware::{BackendName, Hardware},
    wire::Claim,
};
use serde_json::{Value, json};

use super::super::{FormReason, Said, choose, entry, usable};

const BOTH: [Backend; 2] = [Backend::Cuda, Backend::Rocm];
const GPUS: [BackendName; 2] = [BackendName::Cuda, BackendName::Rocm];

fn claim(applications: &str, graphics: Option<&str>) -> Claim {
    let mut body = json!({
        "device": "0192f5c4-0000-7000-8000-000000000001", "switch": "off",
        "applications": applications, "types": ["application_apply"], "kinds": ["host"],
        "os": "linux", "architecture": "x86_64",
        "free": {"slots": 0, "memoryBytes": 0, "diskBytes": 0}
    });
    if let Some(graphics) = graphics {
        body["graphicsProcessors"] = Value::from(graphics);
    }
    serde_json::from_value(body).expect("a claim")
}

#[test]
fn h281_a_recipe_with_no_gpu_form_takes_compose_yaml() {
    let form = choose(&[], Said::On, &GPUS);
    assert_eq!((form.backend, form.reason), (None, FormReason::NoGpuForm));
    assert_eq!(form.file(), "compose.yaml");
}

#[test]
fn h281_a_setting_that_is_off_not_said_or_stale_takes_compose_yaml() {
    for (said, reason) in [
        (Said::Off, FormReason::SettingOff),
        (Said::NotSaid, FormReason::SettingNotSaid),
        (Said::NoRecentClaim, FormReason::NoRecentClaim),
    ] {
        let form = choose(&BOTH, said, &GPUS);
        assert_eq!((form.backend, form.reason), (None, reason), "{said:?}");
        assert!(form.reason.text().starts_with("compose.yaml: "));
    }
}

#[test]
fn h281_on_takes_cuda_before_rocm_and_only_a_form_of_a_usable_backend() {
    let cases: [(&[Backend], &[BackendName], Option<Backend>); 6] = [
        (&BOTH, &GPUS, Some(Backend::Cuda)),
        (&BOTH, &[BackendName::Rocm], Some(Backend::Rocm)),
        (&[Backend::Rocm], &GPUS, Some(Backend::Rocm)),
        (&[Backend::Rocm], &[BackendName::Cuda], None),
        (
            &[Backend::Cuda],
            &[BackendName::Vulkan, BackendName::Cpu],
            None,
        ),
        (&BOTH, &[], None),
    ];
    for (forms, usable, backend) in cases {
        let form = choose(forms, Said::On, usable);
        assert_eq!(form.backend, backend, "{forms:?} {usable:?}");
        if backend.is_none() {
            assert_eq!(form.reason, FormReason::NoUsableGpu);
        }
    }
    let cuda = choose(&BOTH, Said::On, &GPUS);
    assert_eq!(cuda.file(), "compose.cuda.yaml");
    assert_eq!(
        cuda.reason.text(),
        "the GPU form for CUDA: the machine gives a graphics processor of NVIDIA"
    );
}

#[test]
fn h281_a_backend_with_a_state_is_not_usable() {
    let hardware: Hardware = serde_json::from_value(json!({
        "systemMemoryBytes": 1, "cpuFeatures": [],
        "backends": [{"name": "cuda", "state": "no_driver"}, {"name": "rocm"}, {"name": "cpu"}]
    }))
    .expect("hardware values");
    assert_eq!(
        usable(Some(&hardware)),
        [BackendName::Rocm, BackendName::Cpu]
    );
    assert_eq!(usable(None), []);
}

fn said_by(claim: &Claim) -> Said {
    Said::of(Some((claim.applications, claim.graphics_processors)))
}

#[test]
fn h281_the_member_on_with_applications_off_reads_as_not_said() {
    assert_eq!(said_by(&claim("on", Some("on"))), Said::On);
    assert_eq!(said_by(&claim("on", Some("off"))), Said::Off);
    assert_eq!(said_by(&claim("on", None)), Said::NotSaid);
    let widened = claim("off", Some("on"));
    assert_eq!(said_by(&widened), Said::NotSaid);
    assert_eq!(choose(&BOTH, said_by(&widened), &GPUS).backend, None);
    assert_eq!(Said::of(None), Said::NoRecentClaim);
}

#[test]
fn h281_the_install_takes_the_text_of_the_chosen_form() {
    let kokoro = entry("kokoro").expect("the shipped kokoro entry");
    assert_eq!(kokoro.form_backends(), BOTH);
    for backend in BOTH {
        let form = choose(
            &kokoro.form_backends(),
            Said::On,
            &[match backend {
                Backend::Cuda => BackendName::Cuda,
                Backend::Rocm => BackendName::Rocm,
            }],
        );
        let text = kokoro.compose_of(form.backend);
        let shipped = kokoro.gpu_forms.iter().find(|gpu| gpu.backend == backend);
        assert_eq!(Some(text), shipped.map(|gpu| gpu.compose.as_str()));
        assert_ne!(text, kokoro.compose);
    }
    assert_eq!(kokoro.compose_of(None), kokoro.compose);
}
