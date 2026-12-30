//! A model with a draft head in its own file (C3-MTP): the preset that the router reads, on the qualified Metal.
use super::*;

const DRAFTS: &str = "spec-type = draft-mtp\n";

/// A header with `heads` draft layers, as the converter of llama.cpp writes it.
fn header(heads: u32) -> Vec<u8> {
    let word = |text: &str| {
        [
            (text.len() as u64).to_le_bytes().as_slice(),
            text.as_bytes(),
        ]
        .concat()
    };
    [
        b"GGUF".to_vec(),
        3_u32.to_le_bytes().to_vec(),
        0_u64.to_le_bytes().to_vec(),
        2_u64.to_le_bytes().to_vec(),
        word("general.architecture"),
        8_u32.to_le_bytes().to_vec(),
        word("qwen4exp"),
        word("qwen4exp.nextn_predict_layers"),
        4_u32.to_le_bytes().to_vec(),
        heads.to_le_bytes().to_vec(),
    ]
    .concat()
}

impl Node {
    fn copy_with(&self, heads: u32, projector: bool) -> Uuid {
        let copy = Uuid::now_v7();
        copy_in(self.root.path(), copy);
        let folder = self
            .root
            .path()
            .join("models/copies")
            .join(copy.to_string());
        std::fs::write(folder.join("model.gguf"), header(heads)).expect("a model file");
        if projector {
            std::fs::write(folder.join("mmproj-F16.gguf"), b"GGUF").expect("a projector");
        }
        copy
    }

    fn preset(&self) -> String {
        let folder = folders(self.root.path()).server(self.server);
        std::fs::read_to_string(folder.join("preset.ini")).expect("the preset")
    }
}

#[tokio::test]
async fn only_a_text_model_with_a_head_drafts_and_only_on_metal() {
    for (heads, projector, drafts) in [
        (1, false, cfg!(target_os = "macos")),
        (0, false, false),
        (1, true, false),
    ] {
        let node = node().await;
        let copy = node.copy_with(heads, projector);
        assert_eq!(node.load(copy, None, false).await, Ok(()));
        assert_eq!(
            node.preset().contains(DRAFTS),
            drafts,
            "{heads} {projector}"
        );
    }
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn a_load_that_crashes_with_its_head_is_tried_once_with_no_draft() {
    let node = node().await;
    let copy = node.copy_with(1, false);
    node.fake.lock().expect("the fake").crash_next = 1;
    assert_eq!(node.load(copy, None, false).await, Ok(()));
    assert_eq!(node.state(copy), Some("loaded"));
    assert!(!node.preset().contains(DRAFTS));
    assert_eq!(node.fake.lock().expect("the fake").loads, 2);

    let node = super::node().await;
    let copy = node.copy_with(1, false);
    node.fake.lock().expect("the fake").crash_loads = true;
    assert_eq!(node.load(copy, None, false).await, Err(Cause::LoadCrash));
    assert_eq!(node.fake.lock().expect("the fake").loads, 2);
}
