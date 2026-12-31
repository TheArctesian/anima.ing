//! Which Compose file an install takes (task H281, R-916; K10 Section 4, version 0.12).

use catalogue::gpu::Backend;
use daemon_core::{
    hardware::{BackendName, Hardware},
    wire::Switch,
};
use serde_json::json;

use super::super::{FormReason, Said, choose, entry, usable};

const BOTH: [Backend; 2] = [Backend::Cuda, Backend::Rocm];
const GPUS: [BackendName; 2] = [BackendName::Cuda, BackendName::Rocm];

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

#[test]
fn h281_the_member_of_the_newest_claim_with_applications_on_is_the_setting() {
    assert_eq!(Said::of(Some(Some(Switch::On))), Said::On);
    assert_eq!(Said::of(Some(Some(Switch::Off))), Said::Off);
    assert_eq!(Said::of(Some(None)), Said::NotSaid, "an older program");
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
