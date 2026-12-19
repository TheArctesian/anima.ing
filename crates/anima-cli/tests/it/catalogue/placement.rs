//! The needs and the licence of an entry (HOST-058, HOST-059, task H193), and its cloud places
//! with no sign-in of the Anima.ing account (HOST-061, task H195).

use serde_json::json;

use super::{anima, described, generated};
use crate::kit::fake_hub::{FakeHub, data};

#[tokio::test]
async fn host_058_059_catalogue_show_gives_the_needs_and_the_licence_or_says_not_read() {
    let hub = FakeHub::start().await;
    let mut read = described();
    read["catalogueEntry"]["needs"] =
        json!({ "memoryMib": 8192, "diskGib": 20, "gpu": "REQUIRED", "gpuMemoryMib": 6144 });
    read["catalogueEntry"]["paidHosting"] =
        json!({ "license": "PostgreSQL", "allowed": true, "note": null, "read": "2026-12-18" });
    hub.answer("CatalogueShow", data(read));
    anima(&hub, &["catalogue", "show", "postgresql"])
        .await
        .prints(&[
            "8192 MiB memory, 20 GiB free disk, GPU required (6144 MiB video memory)",
            "allowed on Anima Cloud (PostgreSQL, read 2026-12-18)",
        ]);
    let hub = FakeHub::start().await;
    hub.answer("CatalogueShow", data(generated()));
    anima(&hub, &["catalogue", "show", "jellyfin"])
        .await
        .prints(&[
            "not read: the fit checks no memory, disk or GPU",
            "licence not read: never on Anima Cloud",
        ]);
}

#[tokio::test]
async fn host_061_with_no_sign_in_the_cloud_places_say_how_and_ask_the_hub_nothing() {
    let hub = FakeHub::start().await;
    let run = anima(&hub, &["catalogue", "cloud", "dawarich"]).await;
    assert_eq!(run.code, 4, "{run:?}");
    run.says("run anima billing login");
    assert_eq!(run.stdout, "");
    assert!(
        hub.seen().is_empty(),
        "the hub was asked before the sign-in"
    );
}
