//! The preset and the answers of a `llama_server` router, as llama.cpp b12613 writes them (measured on pop-os,
//! 2026-11-23).

use std::path::Path;

use serde_json::json;
use uuid::Uuid;

use super::{Entry, Status, Use, model_files, preset, statuses, usage};
use crate::model_work::settings::{GpuLayers, ServerSettings};

/// A root that makes `/m/...` absolute: Windows needs a drive.
const ROOT: &str = if cfg!(windows) { "C:" } else { "" };

fn copy(n: u8) -> Uuid {
    Uuid::from_bytes([n; 16])
}

#[test]
fn the_preset_names_each_copy_once_in_a_fixed_order_with_the_settings_of_its_load() {
    let settings = ServerSettings {
        context_tokens: Some(8192),
        gpu_layers: Some(GpuLayers::All),
        ..ServerSettings::default()
    };
    let plain = ServerSettings::default();
    let (model_a, model_b, projector_b) = (
        format!("{ROOT}/m/copies/a/q.gguf"),
        format!("{ROOT}/m/copies/b/q.gguf"),
        format!("{ROOT}/m/copies/b/mmproj-F16.gguf"),
    );
    let second = Entry {
        copy: copy(2),
        model: Path::new(&model_b),
        projector: Some(Path::new(&projector_b)),
        settings: &plain,
        fit: None,
        draft_head: false,
        forgets: false,
    };
    let first = Entry {
        copy: copy(1),
        model: Path::new(&model_a),
        projector: None,
        settings: &settings,
        fit: None,
        draft_head: false,
        forgets: false,
    };
    let text = preset(&[second.clone(), first.clone()]).unwrap_or_default();
    assert_eq!(
        text,
        format!(
            "version = 1\n\n[{}]\nmodel = {model_a}\nctx-size = 8192\nn-gpu-layers = 999\n\n[{}]\nmodel = {model_b}\nmmproj = {projector_b}\n",
            copy(1),
            copy(2)
        )
    );
    assert_eq!(preset(&[first, second]).unwrap_or_default(), text);
}

#[test]
fn only_a_copy_with_a_draft_head_is_told_to_draft() {
    let settings = ServerSettings::default();
    let model = format!("{ROOT}/m/copies/a/q.gguf");
    let entry = |n, draft_head| Entry {
        copy: copy(n),
        model: Path::new(&model),
        projector: None,
        settings: &settings,
        fit: None,
        draft_head,
        forgets: false,
    };
    assert_eq!(
        preset(&[entry(1, true), entry(2, false)]).unwrap_or_default(),
        format!(
            "version = 1\n\n[{}]\nmodel = {model}\nspec-type = draft-mtp\n\n[{}]\nmodel = {model}\n",
            copy(1),
            copy(2)
        )
    );
}

#[test]
fn a_path_that_could_end_a_line_or_start_a_section_is_refused() {
    let plain = ServerSettings::default();
    for path in [
        "relative.gguf",
        "/m/a\nmodel = /x.gguf",
        "/m/[x].gguf",
        "/m/a;b.gguf",
    ] {
        let entry = Entry {
            copy: copy(1),
            model: Path::new(path),
            projector: None,
            settings: &plain,
            fit: None,
            draft_head: false,
            forgets: false,
        };
        assert_eq!(preset(&[entry]), None, "{path:?}");
    }
}

#[test]
fn the_model_file_is_the_one_gguf_or_the_first_part_of_a_split_model() {
    let names = |list: &[&str]| {
        list.iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>()
    };
    let one = names(&["Qwen3-8B-Q4_K_M.gguf", "README.md"]);
    assert_eq!(model_files(&one), Some(("Qwen3-8B-Q4_K_M.gguf", None)));
    let split = names(&[
        "m-00002-of-00002.gguf",
        "m-00001-of-00002.gguf",
        "mmproj-F16.gguf",
    ]);
    assert_eq!(
        model_files(&split),
        Some(("m-00001-of-00002.gguf", Some("mmproj-F16.gguf")))
    );
    assert_eq!(model_files(&names(&["a.gguf", "b.gguf"])), None);
    assert_eq!(model_files(&names(&["mmproj-F16.gguf"])), None);
}

#[test]
fn only_the_copies_of_the_preset_are_read_and_a_failed_load_is_its_own_state() {
    let answer = json!({ "data": [
        { "id": copy(1).to_string(), "source": "preset", "status": { "value": "loading" } },
        { "id": copy(2).to_string(), "source": "preset", "status": { "value": "loaded" } },
        { "id": copy(3).to_string(), "source": "preset", "status": { "value": "unloaded", "failed": true, "exit_code": 1 } },
        { "id": copy(4).to_string(), "source": "preset", "status": { "value": "unloaded" } },
        { "id": "unsloth/Qwen3-8B-GGUF:Q4_K_M", "source": "cache", "status": { "value": "loaded" } },
        { "id": copy(5).to_string(), "source": "models_dir", "status": { "value": "loaded" } },
    ]});
    assert_eq!(
        statuses(&answer),
        [
            (copy(1), Status::Loading),
            (copy(2), Status::Loaded),
            (copy(3), Status::Failed),
            (copy(4), Status::Unloaded),
        ]
    );
}

#[test]
fn the_use_of_a_copy_reads_from_its_counters() {
    let text = "# HELP llamacpp:n_decode_total Total number of llama_decode() calls\n\
                llamacpp:prompt_tokens_total 4\nllamacpp:n_decode_total 7\n\
                llamacpp:requests_processing 1\nllamacpp:requests_deferred 2\n";
    assert_eq!(
        usage(text),
        Some(Use {
            in_progress: 3,
            decodes: 7
        })
    );
    assert_eq!(usage("llamacpp:n_decode_total 7\n"), None);
    assert_eq!(
        usage("llamacpp:requests_processing -1\nllamacpp:n_decode_total 7\n"),
        None
    );
}

#[test]
fn only_the_reserved_devices_are_fitted_without_overriding_whole_layer_selection() {
    use super::{Backend, Fit};

    let settings = ServerSettings::default();
    let model = format!("{ROOT}/m/copies/a/q.gguf");
    let render = |backend, margins| {
        let fit = Fit { backend, margins };
        preset(&[Entry {
            copy: copy(1),
            model: Path::new(&model),
            projector: None,
            settings: &settings,
            fit: Some(&fit),
            draft_head: false,
            forgets: false,
        }])
        .unwrap()
    };
    let mixed = render(Backend::Cuda, vec![(0, 1024), (2, 4096)]);
    assert!(
        mixed.ends_with(
            "device = CUDA0,CUDA2\nsplit-mode = layer\nfit = on\nfit-target = 1024,4096\n"
        )
    );
    assert!(!mixed.contains("tensor-split"));
    let one = render(Backend::Vulkan, vec![(0, 1536)]);
    assert!(one.contains("device = Vulkan0\n"));
    assert!(one.contains("fit-target = 1536\n"));
    assert!(render(Backend::Cuda, vec![]).ends_with("device = none\nn-gpu-layers = 0\n"));
}
