use tracing_subscriber::{
    EnvFilter,
    fmt::{self, MakeWriter},
    prelude::*,
};

use anima_daemon::{
    readers::Platform,
    report::{self, log_file},
};

/// MET-019.
pub(super) fn start() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let path = log_file::path(
        |name| std::env::var(name).ok(),
        Platform::current() == Platform::Macos,
    );
    let opened = path.map(|path| log_file::LogFile::open(path, log_file::BOUND));
    match opened {
        Some(Ok(file)) => start_writer(filter, std::sync::Mutex::new(file)),
        None => start_writer(filter, std::io::stderr),
        Some(Err(error)) => {
            start_writer(filter, std::io::stderr);
            report::log_file_refused(&error);
        }
    }
}

fn start_writer<W>(filter: EnvFilter, writer: W)
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    // The WebSocket codec's trace and debug messages can include screen frame contents.
    let private_frames = tracing_subscriber::filter::filter_fn(|metadata| {
        !matches!(
            metadata.target().split("::").next(),
            Some("tungstenite" | "tokio_tungstenite")
        )
    });
    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_writer(writer).with_filter(private_frames))
        .init();
}
