use super::*;

const SCOPE: [u8; 32] = [7; 32];

fn sample(value: u8) -> NetworkObservation {
    NetworkObservation {
        at: DateTime::from_timestamp_secs(1_800_000_000).unwrap(),
        token: Some([value; 32]),
    }
}

#[test]
fn browse_snapshot_accepts_only_one_distinct_authenticated_network() {
    let observation = sample(1);
    let now = observation.at;
    let mut names = seal::names(SCOPE, observation).unwrap().to_vec();
    let duplicate = seal::names(SCOPE, observation).unwrap();
    assert_ne!(names[0], duplicate[0]);
    names.reverse();
    names.extend(duplicate);
    names.push("unknown".into());
    names.extend(seal::names([9; 32], sample(2)).unwrap());
    assert_eq!(decode(SCOPE, &names, now), Some(observation));
    let mut overflow = names.clone();
    overflow.resize(33, String::new());
    assert_eq!(decode(SCOPE, &overflow, now), None);
    names.extend(seal::names(SCOPE, sample(2)).unwrap());
    assert_eq!(decode(SCOPE, &names, now), None);
}

#[test]
fn fragments_require_the_same_nonce_and_intact_ciphertext() {
    let observation = sample(3);
    let now = observation.at;
    let mut names = seal::names(SCOPE, observation).unwrap();
    assert_eq!(decode([8; 32], &names, now), None);
    assert_eq!(decode(SCOPE, &names[..1], now), None);
    let other = seal::names(SCOPE, observation).unwrap();
    let mixed = [names[0].clone(), other[1].clone()];
    assert_eq!(decode(SCOPE, &mixed, now), None);
    let change = if names[0].as_bytes()[23] == b'A' {
        "B"
    } else {
        "A"
    };
    names[0].replace_range(23..24, change);
    assert_eq!(decode(SCOPE, &names, now), None);
}

#[test]
fn observation_expiry_and_clock_skew_apply_even_to_cached_answers() {
    let observation = sample(4);
    let names = seal::names(SCOPE, observation).unwrap();
    for (age, expected) in [
        (-31, None),
        (-30, Some(observation)),
        (119, Some(observation)),
        (120, None),
    ] {
        assert_eq!(
            decode(SCOPE, &names, observation.at + TimeDelta::seconds(age)),
            expected
        );
    }
}

#[test]
fn multicast_answers_and_withdrawals_contain_only_browsable_ptr_names() {
    let observation = sample(5);
    let names = seal::names(SCOPE, observation).unwrap();
    for ttl in [0_u32, 15] {
        let wire = multicast::packet(&names, ttl).unwrap();
        assert_eq!(&wire[..12], &[0, 0, 132, 0, 0, 0, 0, 2, 0, 0, 0, 0]);
        let mut records = &wire[12..];
        let mut found = Vec::new();
        while !records.is_empty() {
            records = records
                .strip_prefix(b"\x0a_anima-map\x04_udp\x05local\0\0\x0c\0\x01")
                .unwrap();
            assert_eq!(records[..4], ttl.to_be_bytes());
            let size = usize::from(u16::from_be_bytes([records[4], records[5]]));
            let (target, rest) = records[6..].split_at(size);
            assert!(target[0] <= 63);
            let (label, suffix) = target[1..].split_at(usize::from(target[0]));
            assert_eq!(suffix, [0xc0, 12]);
            found.push(String::from_utf8(label.to_vec()).unwrap());
            records = rest;
        }
        assert_eq!(found.len(), 2);
        assert_eq!(decode(SCOPE, &found, observation.at), Some(observation));
    }
}

#[tokio::test(start_paused = true)]
async fn withdrawal_and_unattended_expiry_stop_refreshes_with_a_goodbye() {
    use tokio::time::{Duration, Instant};
    let names = seal::names(SCOPE, sample(6)).unwrap();
    for withdraw in [true, false] {
        let (stop, closed) = oneshot::channel();
        let mut consent = Some(stop);
        let mut packets = Vec::new();
        let start = Instant::now();
        let expires = start + Duration::from_secs(120);
        multicast::announce(names.clone(), expires, closed, |bytes| {
            packets.push((Instant::now(), bytes.to_vec()));
            if withdraw {
                consent.take();
            }
            Ok(())
        })
        .await;
        let end = if withdraw { start } else { expires };
        assert_eq!(
            packets.pop(),
            Some((end, multicast::packet(&names, 0).unwrap()))
        );
        assert_eq!(packets[0], (start, multicast::packet(&names, 15).unwrap()));
        if withdraw {
            assert_eq!(packets.len(), 1);
        } else {
            assert!(packets.last().unwrap().0 > start + Duration::from_secs(105));
            assert!(packets.iter().all(|(at, _)| *at < expires));
        }
    }
}
