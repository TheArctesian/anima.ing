use super::*;

const ID: &str = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";

fn read(line: &str) -> Result<Command, Failure> {
    let line = line.replace("ID", ID).replace("COPY", &"ab".repeat(32));
    parse(&line.split(' ').map(str::to_owned).collect::<Vec<_>>())
}

#[test]
fn each_command_of_the_contract_is_understood() {
    for line in [
        "status --json",
        "plan",
        "plan server",
        "place list",
        "place add --input-fd 3",
        "place add --json --input-fd 0",
        "place check ID",
        "place forget ID",
        "place take-over ID --old-server-off",
        "recovery create ID",
        "recovery check ID --key-fd 0",
        "run --due",
        "run folder:ID --place ID",
        "run server --job ID --place ID",
        "run --all --place ID",
        "run --all --place ID --job ID",
        "cancel ID",
        "copies",
        "copies app:photos",
        "copies --newest",
        "copies app:photos --newest",
        "files COPY /",
        "files COPY /a --first 1000",
        "restore COPY server",
        "restore COPY folder:ID --path /a --job ID",
        "adopt --input-fd 3",
        "test --due",
        "test --place ID --job ID",
        "cleanup --place ID",
        "cleanup --place ID --agree --job ID",
        "recover",
        "people COPY",
        "restore-people COPY",
        "restore-people COPY --job ID",
    ] {
        assert!(read(line).is_ok(), "{line}");
    }
}

#[test]
fn other_words_are_refused() {
    for line in [
        "",
        "stop",
        "run server",
        "run --all",
        "run --all server --place ID",
        "run server --place",
        "run server --place ID --now",
        "place take-over ID",
        "place add",
        "place remove ID",
        "recovery check ID",
        "files COPY",
        "restore COPY",
        "copies --all",
        "copies server server",
        "restore latest server",
        "cleanup",
        "test",
        "cancel 1",
        "people",
        "people server",
        "restore-people",
        "restore-people COPY --replace",
    ] {
        assert_eq!(read(line).unwrap_err().reason, Reason::BadRequest, "{line}");
    }
}
