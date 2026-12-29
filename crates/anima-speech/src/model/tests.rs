use super::*;

fn folder(names: &[&str]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().expect("a folder");
    for name in names {
        std::fs::write(folder.path().join(name), b"").expect("a file");
    }
    folder
}

const ALL: [&str; 4] = [
    "encoder.int8.onnx",
    "decoder.int8.onnx",
    "joiner.int8.onnx",
    "tokens.txt",
];

#[test]
fn exactly_the_four_files_are_a_model() {
    assert!(Model::open(folder(&ALL).path()).is_ok());
    let missing = folder(&ALL[1..]);
    assert!(matches!(
        Model::open(missing.path()),
        Err(ModelError::Files)
    ));
    let extra = folder(&ALL);
    std::fs::write(extra.path().join("encoder.weights"), b"").expect("a file");
    assert!(matches!(Model::open(extra.path()), Err(ModelError::Files)));
}

#[test]
fn a_long_list_of_tokens_is_refused() {
    let long = folder(&ALL);
    let file = File::create(long.path().join(TOKENS)).expect("a file");
    file.set_len(MAX_TOKENS_BYTES + 1).expect("a length");
    assert!(matches!(Model::open(long.path()), Err(ModelError::Tokens)));
}

#[cfg(unix)]
#[test]
fn a_link_is_not_a_file_of_the_model() {
    let linked = folder(&ALL[1..]);
    std::os::unix::fs::symlink("/etc/hosts", linked.path().join(ALL[0])).expect("a link");
    assert!(matches!(Model::open(linked.path()), Err(ModelError::Files)));
}
