//! The frames of the applications socket, for the programs that the tests put in its place.
use anima_applications_wire::Reply;
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::UnixStream,
};

pub(super) async fn read<T: serde::de::DeserializeOwned>(stream: &mut UnixStream) -> T {
    let length = stream.read_u32().await.unwrap() as usize;
    let mut body = vec![0; length];
    stream.read_exact(&mut body).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

pub(super) async fn write_reply(stream: &mut UnixStream, reply: &Reply) {
    let body = serde_json::to_vec(reply).unwrap();
    stream
        .write_u32(u32::try_from(body.len()).unwrap())
        .await
        .unwrap();
    stream.write_all(&body).await.unwrap();
}
