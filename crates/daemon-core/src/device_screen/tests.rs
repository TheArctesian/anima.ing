use super::*;

fn frame(observation: u128, number: u64) -> ScreenFrame {
    ScreenFrame {
        reference: FrameReference {
            generation: NonZeroU32::MIN,
            observation: Uuid::from_u128(observation),
            number,
        },
        display: Display {
            width: NonZeroU16::new(600).unwrap(),
            height: NonZeroU16::new(900).unwrap(),
            orientation: Orientation::Portrait,
        },
    }
}

#[test]
fn input_requires_the_latest_frame_and_a_live_matching_generation() {
    let now = Instant::now();
    let mut stream = ScreenObservations::new(NonZeroU32::MIN);
    let old = frame(1, 20);
    let current = frame(1, 21);
    stream.observe(old, now).unwrap();
    stream.observe(current, now).unwrap();
    assert_eq!(stream.observe(old, now), Err(Refused::FrameChanged));
    let live = Some(NonZeroU32::MIN);
    assert_eq!(
        stream.input_display(live, old.reference, now),
        Err(Refused::FrameChanged)
    );
    let edge = now + Duration::from_secs(2);
    assert_eq!(
        stream.input_display(live, current.reference, edge),
        Ok(current.display)
    );
    assert_eq!(
        stream.input_display(live, current.reference, edge + Duration::from_nanos(1)),
        Err(Refused::FrameChanged)
    );
    for ended in [None, NonZeroU32::new(2)] {
        assert_eq!(
            stream.input_display(ended, current.reference, now),
            Err(Refused::LeaseEnded)
        );
    }
}

#[test]
fn rotation_and_lifetime_end_the_observation_even_when_frames_keep_arriving() {
    let now = Instant::now();
    let mut stream = ScreenObservations::new(NonZeroU32::MIN);
    let first = frame(1, 20);
    let mut rotated = frame(1, 21);
    rotated.display.orientation = Orientation::LandscapeLeft;
    stream.observe(first, now).unwrap();
    assert_eq!(stream.observe(rotated, now), Err(Refused::ObservationEnded));
    let live = Some(NonZeroU32::MIN);
    assert_eq!(
        stream.input_display(live, first.reference, now),
        Err(Refused::ObservationEnded)
    );

    rotated.reference = frame(2, 22).reference;
    stream.observe(rotated, now).unwrap();
    assert_eq!(
        stream.observe(frame(1, 23), now),
        Err(Refused::ObservationEnded)
    );
    rotated.reference.number = 23;
    stream
        .observe(rotated, now + Duration::from_secs(29))
        .unwrap();
    let expired = now + Duration::from_secs(30);
    assert_eq!(
        stream.input_display(live, rotated.reference, expired),
        Err(Refused::ObservationEnded)
    );
    rotated.reference.number = 24;
    assert_eq!(
        stream.observe(rotated, expired),
        Err(Refused::ObservationEnded)
    );
}
