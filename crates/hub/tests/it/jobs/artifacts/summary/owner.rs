//! A2z: a disposable owner statement and a separately captured Hub upload response.
//! No enrollment, worker measurement, persistent checkpoint or source assertion on the API.
use super::{
    super::Offer, Case, PVE_01, PgPool, Receipt, Uuid, Value, digest, image_archive, json,
    manifests::index_archive,
};
use oci_artifact::{Claim, Platform, verify_target};
use ring::signature::{ED25519, Ed25519KeyPair, KeyPair as _, UnparsedPublicKey};
use std::{fs, io::Cursor};

/// Test inputs only. No serialization here defines a wire contract.
#[derive(Clone, serde::Serialize)]
struct Statement {
    source: Value,
    offer: Offer,
    child: String,
}

impl Statement {
    fn message(&self) -> Vec<u8> {
        serde_json::to_vec(&("synthetic-owner/1", self)).unwrap()
    }
}

struct Expected {
    source: Value,
    owner: Vec<u8>,
    intake: Receipt,
}

impl Expected {
    fn matches(
        &self,
        signed: &Statement,
        signature: &[u8],
        (receipt, bytes): (&Receipt, &[u8]),
    ) -> bool {
        let offer = &signed.offer;
        if !receipt.valid()
            || receipt != &self.intake
            || receipt.artifact != *offer
            || self.source != signed.source
            || !signed.source["checkout"].is_string()
            || signed.source["checkout"] != signed.source["parameters"]["commit"]
            || signed.source["builder"] != json!(receipt.device)
            || signed.source["job"] != json!(offer.job)
            || signed.source["attempt"] != json!(offer.attempt)
            || UnparsedPublicKey::new(&ED25519, &self.owner)
                .verify(&signed.message(), signature)
                .is_err()
        {
            return false;
        }
        let claim = Claim {
            bytes: offer.bytes,
            archive_digest: &offer.archive_digest,
            manifest_digest: &offer.manifest_digest,
        };
        // This fixture authorizes only the Linux x86_64 input below.
        let platform = Platform {
            os: "linux".to_owned(),
            architecture: "amd64".to_owned(),
            variant: None,
        };
        signed.source["parameters"]["target"] == "linux-x86_64"
            && verify_target(&mut Cursor::new(bytes), claim, &platform).is_ok_and(|image| {
                image.claimed.digest == offer.manifest_digest
                    && image.manifest_digest == signed.child
            })
    }
}

fn commitment(case: &Case) -> Value {
    let job = &case.claim;
    let input = &case.input["input"];
    assert_eq!(
        job["repository"],
        json!({"forge":"github","owner":"me","name":"source"})
    );
    assert_eq!(
        job["parameters"],
        json!({
            "recipe":"source_image_v1","strategy":"auto","trigger":"operator","origin":"other",
            "commit":input["commit"],"target":"linux-x86_64"
        })
    );
    assert_eq!(job["secrets"], json!([]));
    assert!(job["project"].is_string() && job["limits"].is_object());
    // Simulate one protected checkout and execution. Forge ID 31 is the public
    // repository supplied by Case. The builder's local execution is not a Hub job ID.
    json!({
        "operator":case.owner, "request":input["request"], "account":case.account,
        "project":job["project"], "repository":input["repository"], "forgeId":"31",
        "origin":job["repository"], "job":job["id"], "attempt":job["attempt"],
        "parameters":job["parameters"], "limits":job["limits"], "builder":PVE_01,
        "association":Uuid::now_v7(), "enrollment":Uuid::now_v7(), "execution":Uuid::now_v7(),
        "checkout":input["commit"], "context":digest(b"filtered synthetic input"),
        "strategy":"dockerfile", "toolchain":digest(b"synthetic builder"),
    })
}

// A2k. Use the worker's actual comparisons on synthetic local receipts, with
// the Hub claim and the original intake obtained from the disposable routes.
// No checkout is executed and the local IDs are independent of the Hub's.
fn observed(case: &Case, expected: &Value) -> Value {
    use daemon_core::source_jobs::evidence::{built, checkout};

    let job = serde_json::from_value(case.claim.clone()).unwrap();
    let ids = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let source = json!({
        "repository":{"forge":"github","owner":"me","name":"source"},
        "commit":"ab".repeat(20)
    });
    let receipt = json!({"phase":"ready","source":source});
    let result = json!({
        "schema":1,"integrityVerified":true,"source":source,
        "workspace":ids.0,"generation":1,"context":ids.1,"attempt":ids.2,
        "sourceDigest":digest(b"filtered synthetic input"),
        "strategy":"dockerfile", "toolchain":digest(b"synthetic builder")
    });
    let commit = checkout(&job, &receipt).unwrap();
    assert_eq!(built(&job, ids, &result), Some(commit));

    let mut changed = receipt.clone();
    changed["source"]["commit"] = json!("cd".repeat(20));
    assert!(checkout(&job, &changed).is_none());
    let mut wrong = result.clone();
    wrong["source"] = changed["source"].clone();
    assert!(built(&job, ids, &wrong).is_none());

    let mut measured = expected.clone();
    measured["checkout"] = json!(commit);
    measured["context"] = result["sourceDigest"].clone();
    measured["strategy"] = result["strategy"].clone();
    measured["toolchain"] = result["toolchain"].clone();
    measured
}

fn key() -> Ed25519KeyPair {
    let seed = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
    Ed25519KeyPair::from_pkcs8(seed.as_ref()).unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn a2z_requires_independent_owner_and_original_intake(pool: PgPool) {
    let case = Case::new(pool).await;
    let signer = key();
    let expected = Expected {
        source: commitment(&case),
        owner: signer.public_key().as_ref().to_vec(),
        intake: case.intake.clone(),
    };
    let (bytes, child) = image_archive();
    let mut statement = Statement {
        source: observed(&case, &expected.source),
        offer: super::offered(&case.claim),
        child,
    };
    statement.offer.bytes = bytes.len() as u64;
    statement.offer.archive_digest = digest(&bytes);
    statement.offer.manifest_digest.clone_from(&statement.child);
    let signature = signer.sign(&statement.message());
    let stored = case.archive().join("archive.oci");
    let record = case.archive().join("receipt.json");
    let original = fs::read(&stored).unwrap();
    let receipt: Receipt = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
    assert!(expected.matches(&statement, signature.as_ref(), (&receipt, &original)));
    assert!(!expected.matches(
        &statement,
        key().sign(&statement.message()).as_ref(),
        (&receipt, &original)
    ));
    assert!(!expected.matches(&statement, signature.as_ref(), (&receipt, &original[1..])));
    case.positive(&case.token).await;

    check_index(&expected.source, &signer);
    check_replacements(&expected, &signer, &statement, (&receipt, &original));

    // A later receipt cannot create its own checkpoint. Changing only a tar
    // timestamp also keeps the operator-visible digest, size and platform.
    let mut later = receipt.clone();
    later.id = Uuid::now_v7();
    fs::write(&record, serde_json::to_vec(&later).unwrap()).unwrap();
    case.positive(&case.linked).await;
    assert!(!expected.matches(&statement, signature.as_ref(), (&later, &original)));

    let mut alternate = original.clone();
    let mut header = tar::Header::from_byte_slice(&original[..512]).clone();
    header.set_mtime(42);
    header.set_cksum();
    alternate[..512].copy_from_slice(header.as_bytes());
    later = receipt.clone();
    later.artifact.archive_digest = digest(&alternate);
    assert_ne!(
        later.artifact.archive_digest,
        receipt.artifact.archive_digest
    );
    fs::write(&stored, &alternate).unwrap();
    fs::write(&record, serde_json::to_vec(&later).unwrap()).unwrap();
    case.positive(&case.token).await;
    assert!(!expected.matches(&statement, signature.as_ref(), (&receipt, &alternate)));
    statement.offer = later.artifact.clone();
    let new_signature = signer.sign(&statement.message());
    assert!(!expected.matches(&statement, new_signature.as_ref(), (&later, &alternate)));
    case.pool.close().await;
}

fn check_replacements(
    expected: &Expected,
    signer: &Ed25519KeyPair,
    statement: &Statement,
    (receipt, original): (&Receipt, &[u8]),
) {
    // Agreement between the two records cannot excuse a different checkout.
    let mut mismatch = statement.clone();
    mismatch.source["checkout"] = json!("cd".repeat(20));
    let inconsistent = Expected {
        owner: expected.owner.clone(),
        source: mismatch.source.clone(),
        intake: receipt.clone(),
    };
    let signature = signer.sign(&mismatch.message());
    assert!(!inconsistent.matches(&mismatch, signature.as_ref(), (receipt, original)));

    // Even a genuine signature for a different execution is insufficient.
    for field in statement.source.as_object().unwrap().keys() {
        let mut changed = statement.clone();
        match field.as_str() {
            "attempt" => changed.source[field] = json!(2),
            "parameters" => changed.source[field]["commit"] = json!("cd".repeat(20)),
            "origin" => changed.source[field]["owner"] = json!("other"),
            "limits" => changed.source[field]["memoryBytes"] = json!(536_870_912),
            "checkout" => changed.source[field] = json!("cd".repeat(20)),
            "forgeId" => changed.source[field] = json!("32"),
            "context" | "toolchain" => changed.source[field] = json!(digest(b"other")),
            "strategy" => changed.source[field] = json!("railpack"),
            _ => changed.source[field] = json!(Uuid::now_v7()),
        }
        let other = signer.sign(&changed.message());
        assert!(
            !expected.matches(&changed, other.as_ref(), (receipt, original)),
            "{field}"
        );
    }
}

fn check_index(source: &Value, signer: &Ed25519KeyPair) {
    // A separate synthetic upload, distinct from the direct-manifest job.
    let mut source = source.clone();
    let job = Uuid::now_v7();
    source["job"] = json!(job);
    source["request"] = json!(Uuid::now_v7());
    source["execution"] = json!(Uuid::now_v7());
    let (archive, parent) = index_archive();
    let (_, child) = image_archive();
    assert_ne!(child, parent);
    let offer = Offer {
        job,
        attempt: 1,
        bytes: archive.len() as u64,
        archive_digest: digest(&archive),
        manifest_digest: parent.clone(),
    };
    let receipt = Receipt {
        version: 1,
        id: Uuid::now_v7(),
        device: PVE_01.parse().unwrap(),
        artifact: offer.clone(),
    };

    let expected = Expected {
        owner: signer.public_key().as_ref().to_vec(),
        source: source.clone(),
        intake: receipt.clone(),
    };
    let mut statement = Statement {
        source,
        offer,
        child,
    };
    let signature = signer.sign(&statement.message());
    assert!(expected.matches(&statement, signature.as_ref(), (&receipt, &archive)));
    statement.child = parent;
    let other = signer.sign(&statement.message());
    assert!(!expected.matches(&statement, other.as_ref(), (&receipt, &archive)));
}
