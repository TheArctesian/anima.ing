//! Property tests of the parsers that read builder and bucket bytes (BLD-064, BLD-065, UPD-010).

use proptest::prelude::*;
use serde_json::json;

use super::file;
use crate::fleet::builds::{
    model::{Target, UploadedFile},
    publishing::{
        feed::{Expected, check},
        files::{Received, check_sums},
    },
};

fn files() -> Vec<UploadedFile> {
    vec![
        file("Anima_0.1.12_amd64.AppImage", b"app"),
        file("SHA256SUMS", b"sums"),
    ]
}

fn expected(files: &[UploadedFile]) -> Expected<'_> {
    Expected {
        target: Target::LinuxX86_64,
        version: "0.1.12".parse().unwrap(),
        public_base: "https://releases.anima.ing",
        files,
        floor: None,
    }
}

fn read_back(reported: &UploadedFile, bytes: &[u8], cuts: &[usize]) -> Result<Vec<u8>, String> {
    let mut received = Received::new(reported);
    let mut start = 0;
    let mut ends: Vec<usize> = cuts.iter().map(|cut| cut % (bytes.len() + 1)).collect();
    ends.push(bytes.len());
    ends.sort_unstable();
    for end in ends {
        received.push(&bytes[start..end])?;
        start = end;
    }
    received.finish()
}

proptest! {
    #[test]
    fn bld_065_any_json_shape_is_checked_without_a_panic(
        version in "[0-9.]{0,8}",
        key in "[a-z0-9-]{0,16}",
        url in ".{0,64}",
        signature in ".{0,64}",
    ) {
        let files = files();
        let feed = json!({
            "version": version,
            "platforms": { key: { "signature": signature, "url": url } },
        });
        prop_assert!(check(&feed.to_string(), &expected(&files)).is_err());
    }

    #[test]
    fn upd_010_sums_pass_only_with_the_one_right_line(
        lines in prop::collection::vec(
            (any::<bool>(), prop::sample::select(vec!["  ", " ", ""]), any::<bool>()),
            0..3,
        ),
        end in prop::sample::select(vec!["", "\n"]),
    ) {
        let files = files();
        let (right, wrong) = (files[0].sha256.clone(), "0".repeat(64));
        let text: Vec<String> = lines
            .iter()
            .map(|(sum, gap, name)| {
                let sum = if *sum { &right } else { &wrong };
                let name = if *name { files[0].name.as_str() } else { "other" };
                format!("{sum}{gap}{name}")
            })
            .collect();
        let sums = text.join("\n") + end;
        let listed = lines == [(true, "  ", true)];
        prop_assert_eq!(check_sums(sums.as_bytes(), &files).is_ok(), listed, "{}", sums);
    }

    #[test]
    fn bld_064_a_read_back_passes_only_with_its_own_bytes(
        bytes in prop::collection::vec(any::<u8>(), 0..256),
        other in prop::collection::vec(any::<u8>(), 0..256),
        cuts in prop::collection::vec(any::<usize>(), 0..6),
    ) {
        let reported = file("SHA256SUMS", &bytes);
        prop_assert_eq!(read_back(&reported, &bytes, &cuts), Ok(bytes.clone()));
        prop_assert_eq!(read_back(&reported, &other, &cuts).is_ok(), other == bytes);
    }
}
