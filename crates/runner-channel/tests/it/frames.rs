use anima_runner_channel::frame::{self, FrameError, LARGEST};

async fn read_all(mut bytes: &[u8]) -> Vec<Result<Option<Vec<u8>>, FrameError>> {
    let mut read = Vec::new();
    loop {
        let one = frame::read(&mut bytes)
            .await
            .map(|body| body.map(|body| body.to_vec()));
        let end = !matches!(one, Ok(Some(_)));
        read.push(one);
        if end {
            return read;
        }
    }
}

fn header(length: u32) -> Vec<u8> {
    length.to_be_bytes().to_vec()
}

#[tokio::test]
async fn k12_4_3_frames_written_are_read_back_in_order() {
    let mut wire = Vec::new();
    frame::write(&mut wire, b"first").await.expect("written");
    frame::write(&mut wire, &[7; 300]).await.expect("written");
    let read = read_all(&wire).await;
    assert_eq!(read[0], Ok(Some(b"first".to_vec())));
    assert_eq!(read[1], Ok(Some(vec![7; 300])));
    assert_eq!(read[2], Ok(None));
}

#[tokio::test]
async fn k12_4_3_a_length_of_zero_or_above_one_mib_is_refused_before_the_body() {
    assert_eq!(
        frame::read(&mut &header(0)[..]).await,
        Err(FrameError::Empty)
    );
    // No body follows: the reader must refuse on the header alone, without waiting or reserving.
    let over = u32::try_from(LARGEST + 1).expect("fits");
    assert_eq!(
        frame::read(&mut &header(over)[..]).await,
        Err(FrameError::TooLarge)
    );
    assert_eq!(
        frame::read(&mut &header(u32::MAX)[..]).await,
        Err(FrameError::TooLarge)
    );
}

#[tokio::test]
async fn k12_4_3_a_frame_of_exactly_one_mib_is_read() {
    let mut wire = Vec::new();
    frame::write(&mut wire, &vec![1; LARGEST])
        .await
        .expect("written");
    let body = frame::read(&mut &wire[..])
        .await
        .expect("read")
        .expect("a frame");
    assert_eq!(body.len(), LARGEST);
}

#[tokio::test]
async fn k12_4_3_a_writer_refuses_an_empty_or_oversize_frame() {
    let mut wire = Vec::new();
    assert_eq!(frame::write(&mut wire, b"").await, Err(FrameError::Empty));
    assert_eq!(
        frame::write(&mut wire, &vec![0; LARGEST + 1]).await,
        Err(FrameError::TooLarge)
    );
    assert!(wire.is_empty(), "nothing was written");
}

#[tokio::test]
async fn k12_4_3_a_length_that_lies_is_truncated() {
    let mut wire = header(10);
    wire.extend_from_slice(b"short");
    assert_eq!(
        frame::read(&mut &wire[..]).await,
        Err(FrameError::Truncated)
    );
    assert_eq!(
        frame::read(&mut &[0_u8, 0][..]).await,
        Err(FrameError::Truncated)
    );
}

#[tokio::test]
async fn k12_4_3_a_frame_split_across_reads_is_whole() {
    let (mut client, mut server) = tokio::io::duplex(8);
    let writer = tokio::spawn(async move {
        frame::write(&mut client, &[5; 100]).await.expect("written");
    });
    let body = frame::read(&mut server)
        .await
        .expect("read")
        .expect("a frame");
    writer.await.expect("joined");
    assert_eq!(&*body, &[5; 100][..]);
}
