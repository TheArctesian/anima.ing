//! Other valid storage evidence must not satisfy the recovered target.
use super::{
    super::{downloads::read, images::platform_archive},
    Case, PERMITTED, PgPool, StatusCode, Value, digest, image_archive, json, refused, request,
    send,
};
use std::io::Read as _;

pub(super) fn index_archive() -> (Vec<u8>, String) {
    let (bytes, _) = image_archive();
    let mut src = tar::Archive::new(bytes.as_slice());
    let mut dest = tar::Builder::new(Vec::new());
    let mut selected = String::new();
    for entry in src.entries().unwrap() {
        let mut entry = entry.unwrap();
        let path = entry.path().unwrap().into_owned();
        let mut body = Vec::new();
        entry.read_to_end(&mut body).unwrap();
        if path == std::path::Path::new("index.json") {
            selected = digest(&body);
            let name = format!("blobs/sha256/{}", &selected[7..]);
            dest.append_data(&mut entry.header().clone(), name, body.as_slice())
                .unwrap();
            body = serde_json::to_vec(&json!({"schemaVersion":2,"manifests":[{
                "mediaType":"application/vnd.oci.image.index.v1+json",
                "digest":selected,"size":body.len()}]}))
            .unwrap();
        }
        let mut hdr = entry.header().clone();
        hdr.set_size(body.len() as u64);
        dest.append_data(&mut hdr, path, body.as_slice()).unwrap();
    }
    (dest.into_inner().unwrap(), selected)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn a2s_rejects_valid_index_and_wrong_platform_archive(pool: PgPool) {
    let case = Case::new(pool).await;
    let receipt = case.archive().join("receipt.json");
    let mut record: Value = serde_json::from_slice(&std::fs::read(&receipt).unwrap()).unwrap();
    let uri = format!(
        "/builds/v1/source-artifacts/{}/{}/image",
        case.input["job"].as_str().unwrap(),
        case.input["attempt"]
    );
    let arm = platform_archive(
        br#"{"os":"linux","architecture":"arm64","rootfs":{"diff_ids":[],"type":"layers"}}"#,
    );
    for (archive, selected) in [arm, index_archive()] {
        record["artifact"]["manifestDigest"] = json!(selected);
        record["artifact"]["archiveDigest"] = json!(digest(&archive));
        record["artifact"]["bytes"] = json!(archive.len());
        std::fs::write(&receipt, record.to_string()).unwrap();
        std::fs::write(case.archive().join("archive.oci"), archive).unwrap();
        assert_eq!(
            read(&case.app, &uri, &case.token, false).await.status(),
            StatusCode::OK
        );
        refused(
            send(&case.app, request(&case.linked, &case.input), PERMITTED).await,
            StatusCode::NOT_FOUND,
        )
        .await;
    }
    case.pool.close().await;
}
