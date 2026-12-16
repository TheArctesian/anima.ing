use super::{Damage, append, checksum, claim, fixture};
use crate::{Claim, Platform, verify, verify_target};
use serde_json::{Value, json};
use std::io::Cursor;

const MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
const INDEX: &str = "application/vnd.oci.image.index.v1+json";

fn linux(arch: &str) -> Platform {
    Platform {
        os: "linux".into(),
        architecture: arch.into(),
        variant: None,
    }
}

struct Layout(tar::Builder<Vec<u8>>);

impl Layout {
    fn blob(&mut self, kind: &str, value: &Value) -> Value {
        let bytes = serde_json::to_vec(value).unwrap();
        let digest = checksum(&bytes);
        append(
            &mut self.0,
            &format!("blobs/sha256/{}", &digest[7..]),
            &bytes,
        );
        json!({"mediaType":kind,"digest":digest,"size":bytes.len()})
    }

    fn image(&mut self, arch: &str, label: &str) -> Value {
        let config = self.blob(
            "application/vnd.oci.image.config.v1+json",
            &json!({
                "architecture":arch,"os":"linux","rootfs":{"type":"layers","diff_ids":[]},
                "config":{"Labels":{"test":label}}
            }),
        );
        self.blob(
            MANIFEST,
            &json!({"schemaVersion":2,"config":config,"layers":[]}),
        )
    }

    fn index(&mut self, children: &[Value]) -> Value {
        self.blob(INDEX, &json!({"schemaVersion":2,"manifests":children}))
    }

    fn finish(mut self, children: &[Value]) -> Vec<u8> {
        append(
            &mut self.0,
            "oci-layout",
            br#"{"imageLayoutVersion":"1.0.0"}"#,
        );
        let index = json!({"schemaVersion":2,"manifests":children});
        append(
            &mut self.0,
            "index.json",
            &serde_json::to_vec(&index).unwrap(),
        );
        self.0.into_inner().unwrap()
    }
}

fn identity<'a>(bytes: &[u8], digest: &'a str, descriptor: &'a Value) -> Claim<'a> {
    Claim {
        bytes: bytes.len() as u64,
        archive_digest: digest,
        manifest_digest: descriptor["digest"].as_str().unwrap(),
    }
}

#[test]
fn direct_and_nested_claims_keep_their_own_identity_and_ignore_attestations() {
    let mut manifests = Vec::new();
    for damage in [Damage::None, Damage::ImageIndex] {
        let (bytes, declared) = fixture(damage);
        let mut archive = Cursor::new(bytes);
        let selection = verify_target(&mut archive, claim(&declared), &linux("amd64")).unwrap();
        assert_eq!(archive.position(), 0);
        assert_eq!(selection.claimed.digest, declared["manifestDigest"]);
        assert_eq!(
            selection.claimed.digest == selection.manifest_digest,
            damage == Damage::None
        );
        manifests.push(selection.manifest_digest);
    }
    assert_eq!(manifests[0], manifests[1]);
}

#[test]
fn two_distinct_target_manifests_refuse_both_claims_in_either_order() {
    for arch in ["amd64", "arm64"] {
        for reversed in [false, true] {
            let mut layout = Layout(tar::Builder::new(Vec::new()));
            let one = layout.image(arch, "one");
            let two = layout.image(arch, "two");
            let parent = layout.index(std::slice::from_ref(&one));
            let mut siblings = [parent.clone(), two.clone()];
            if reversed {
                siblings.reverse();
            }
            let bytes = layout.finish(&siblings);
            let digest = checksum(&bytes);
            for desc in [&one, &two, &parent] {
                let id = identity(&bytes, &digest, desc);
                let mut file = Cursor::new(&bytes);
                assert!(verify(&mut file, id).is_ok());
                assert!(verify_target(&mut file, id, &linux(arch)).is_err());
            }
        }
    }
}

#[test]
fn only_a_target_in_the_claimed_subtree_can_be_selected() {
    let mut layout = Layout(tar::Builder::new(Vec::new()));
    let amd = layout.image("amd64", "one");
    let arm = layout.image("arm64", "two");
    let parent = layout.index(&[amd.clone(), arm.clone(), arm.clone()]);
    let bytes = layout.finish(std::slice::from_ref(&parent));
    let digest = checksum(&bytes);
    let pick = |d: &Value, p: &Platform| {
        verify_target(&mut Cursor::new(&bytes), identity(&bytes, &digest, d), p)
    };
    for (arch, child) in [("amd64", &amd), ("arm64", &arm)] {
        let selected = pick(&parent, &linux(arch)).unwrap();
        assert_eq!(selected.claimed.digest, parent["digest"]);
        assert_eq!(selected.manifest_digest, child["digest"]);
    }
    assert!(pick(&amd, &linux("arm64")).is_err());
    assert!(
        pick(
            &parent,
            &Platform {
                variant: Some("v8".into()),
                ..linux("arm64")
            }
        )
        .is_err()
    );
    assert!(
        pick(
            &parent,
            &Platform {
                os: "windows".into(),
                ..linux("amd64")
            }
        )
        .is_err()
    );
}

#[test]
fn attachment_markers_cannot_hide_a_second_image() {
    let mut layout = Layout(tar::Builder::new(Vec::new()));
    let amd = layout.image("amd64", "one");
    let mut hidden = layout.image("amd64", "two");
    hidden["platform"] = json!({"architecture":"unknown","os":"unknown"});
    let bytes = layout.finish(&[amd.clone(), hidden]);
    let digest = checksum(&bytes);
    let id = identity(&bytes, &digest, &amd);
    let mut file = Cursor::new(&bytes);
    assert!(verify(&mut file, id).is_ok());
    assert!(verify_target(&mut file, id, &linux("amd64")).is_err());
}

#[test]
fn a_claimed_index_cannot_collapse_two_manifests_into_one_platform() {
    let mut layout = Layout(tar::Builder::new(Vec::new()));
    let one = layout.image("arm64", "one");
    let two = layout.image("arm64", "two");
    let parent = layout.index(&[one, two]);
    let bytes = layout.finish(std::slice::from_ref(&parent));
    let digest = checksum(&bytes);
    let id = identity(&bytes, &digest, &parent);
    let mut file = Cursor::new(&bytes);
    assert_eq!(
        verify(&mut file, id).unwrap().image.platforms,
        [linux("arm64")]
    );
    assert!(verify_target(&mut file, id, &linux("arm64")).is_err());
}
