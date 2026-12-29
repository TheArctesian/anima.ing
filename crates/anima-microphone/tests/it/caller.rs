use std::{
    io::Read as _,
    os::unix::net::UnixListener,
    process::{Command, Stdio},
};

#[test]
fn a_program_that_is_not_anima_gets_no_answer() {
    let folder = std::env::temp_dir().join(format!("anima-mic-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let socket = folder.join("s");
    let listener = UnixListener::bind(&socket).unwrap();
    let program = Command::new(env!("CARGO_BIN_EXE_anima-microphone"))
        .arg(&socket)
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let (mut stream, _) = listener.accept().unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).unwrap();
    let ended = program.wait_with_output().unwrap();
    std::fs::remove_dir_all(&folder).unwrap();

    assert_eq!(answer, [] as [u8; 0]);
    assert_eq!(ended.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&ended.stderr).contains("is not Anima"));
}
