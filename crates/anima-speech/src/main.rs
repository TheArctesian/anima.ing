use std::process::ExitCode;

use anima_speech::arguments::{Arguments, KEY_VARIABLE};
use anima_speech::model::Model;
use anima_speech::recognizer::Recognizer;
use anima_speech::server;
use zeroize::Zeroizing;

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    let key = std::env::var(KEY_VARIABLE).ok().map(Zeroizing::new);
    let Some((arguments, key)) = Arguments::read(&mut words).zip(key) else {
        eprintln!(
            "usage: anima-speech --port <port> --model <folder>, with its key in {KEY_VARIABLE}"
        );
        return ExitCode::from(2);
    };
    match run(&arguments, key) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// The daemon stops this program with a `SIGTERM`.
fn stopped() -> std::io::Result<impl Future<Output = ()> + Send> {
    let mut signal = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    Ok(async move {
        signal.recv().await;
    })
}

/// The model loads before the port opens, so a program that can connect can also ask.
fn run(arguments: &Arguments, key: Zeroizing<String>) -> Result<(), Box<dyn std::error::Error>> {
    let model = Model::open(&arguments.model)?;
    let library = std::env::current_exe()?.with_file_name(anima_speech::recognizer::LIBRARY);
    let recognizer = Recognizer::load(&library, &model)?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let ended = stopped()?;
        server::serve(arguments.port, key, recognizer, ended).await
    })?;
    Ok(())
}
