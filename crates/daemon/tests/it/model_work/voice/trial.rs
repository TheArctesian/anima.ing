//! The choice model of a person in the real server, with no hub. Run by hand: `ANIMA_TRIAL_RUNTIME` is the folder of an
//! unpacked llama.cpp release for this machine and `ANIMA_TRIAL_GGUF` a model file. It copies both to a folder that it
//! removes, and it downloads nothing.

use std::time::Instant;

use super::*;

fn input(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(name).expect("the input of the trial"))
}

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a folder");
    for entry in std::fs::read_dir(from).expect("the release") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_folder(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("a copied file");
        }
    }
}

async fn ask(server: &Value, key: Option<&str>) -> (u16, String) {
    let port = &server["port"];
    let mut request = reqwest::Client::new()
        .post(format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .header("content-type", "application/json")
        .body(json!({
            "model": server["copy"], "max_tokens": 8, "temperature": 0,
            "chat_template_kwargs": { "enable_thinking": false },
            "messages": [{ "role": "user", "content":
                "Say only the number of the button for \"turn the sound off\". 1: Mute. 2: Share screen. 3: Leave." }],
        }).to_string());
    if let Some(key) = key {
        request = request.bearer_auth(key);
    }
    let answer = request.send().await.expect("an answer");
    let status = answer.status().as_u16();
    let bytes = answer.bytes().await.unwrap_or_default();
    let body: Value = serde_json::from_slice(&bytes).unwrap_or_default();
    let text = body["choices"][0]["message"]["content"].as_str();
    (status, text.unwrap_or_default().to_owned())
}

#[tokio::test]
#[ignore = "needs a llama.cpp release and a model file on this machine"]
async fn voc_044_a_real_model_answers_after_a_restart_with_no_hub() {
    let machine = Machine::new(41_960);
    let folder = machine.node().folders.release(&release());
    std::fs::remove_dir_all(&folder).expect("the fake release goes");
    copy_folder(&input("ANIMA_TRIAL_RUNTIME"), &folder);
    std::fs::create_dir_all(folder.join("bin")).expect("a folder");
    let program = folder.join(PROGRAM);
    std::fs::rename(folder.join("llama-server"), &program).expect("the program");
    for entry in std::fs::read_dir(&folder).expect("the release") {
        let path = entry.expect("an entry").path();
        if path
            .extension()
            .is_some_and(|kind| kind == "dylib" || kind == "so")
        {
            let name = path.file_name().expect("a name");
            std::fs::copy(&path, folder.join("bin").join(name)).expect("a library");
        }
    }
    let model = machine.folder(COPY).join("model.gguf");
    std::fs::remove_file(&model).expect("the fake model goes");
    std::fs::copy(input("ANIMA_TRIAL_GGUF"), &model).expect("the model");
    let agreed = anima_daemon::model::voice::agree(&machine.node().folders.models, COPY)
        .expect("the files of the model");
    switch::write(machine.home.dir(), &Switch::on(None, Some(agreed))).expect("on");

    let started = Instant::now();
    let work = machine.start(limits());
    let first = machine.reaches("ready", 90).await;
    eprintln!("first load, with the hub: {:?}", started.elapsed());
    work.end().await;
    assert_eq!(first["state"], "ready", "{first}");

    let started = Instant::now();
    let work = machine.start(Asked::Silent);
    let ready = machine.reaches("ready", 90).await;
    eprintln!("load after a restart, no hub: {:?}", started.elapsed());
    let server = &ready["server"];
    let refused = ask(server, None).await;
    let mut answers = Vec::new();
    for _ in 0..5 {
        let asked = Instant::now();
        answers.push(ask(server, server["key"].as_str()).await);
        eprintln!("answer in {:?}", asked.elapsed());
    }
    work.end().await;

    assert_eq!(refused.0, 401);
    eprintln!("{answers:?}");
    assert!(
        answers
            .iter()
            .all(|(status, text)| *status == 200 && text.trim() == "1")
    );
}

/// `ANIMA_TRIAL_SPEECH` is a folder with `anima-speech` and its libraries, `ANIMA_TRIAL_TRANSDUCER` a folder with the
/// four files of a speech model.
#[tokio::test]
#[ignore = "needs a built anima-speech and a speech model on this machine"]
async fn voc_044_a_real_speech_model_hears_the_recording_of_the_probe() {
    let machine = Machine::new(41_880);
    let folders = machine.node().folders;
    copy_folder(
        &input("ANIMA_TRIAL_SPEECH"),
        &folders.runtimes.join("anima_speech/v1-cpu/bin"),
    );
    copy_folder(&input("ANIMA_TRIAL_TRANSDUCER"), &machine.folder(OTHER));
    std::fs::remove_file(machine.folder(OTHER).join("model.gguf")).expect("the fake model goes");
    let agreed = anima_daemon::model::voice::agree(&folders.models, OTHER).expect("the files");
    switch::write(machine.home.dir(), &Switch::on(Some(agreed), None)).expect("on");
    for asked in [limits(), Asked::Silent] {
        let started = Instant::now();
        let work = machine.start(asked);
        let ready = machine.job_reaches("speech", "ready", 60).await;
        eprintln!("speech after {:?}", started.elapsed());
        work.end().await;
        assert_eq!(ready["state"], "ready", "{ready}");
    }
}
