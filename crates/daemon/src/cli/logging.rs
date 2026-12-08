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
    let log = tracing_subscriber::fmt().with_env_filter(filter);
    match opened {
        Some(Ok(file)) => log.with_writer(std::sync::Mutex::new(file)).init(),
        None => log.with_writer(std::io::stderr).init(),
        Some(Err(error)) => {
            log.with_writer(std::io::stderr).init();
            report::log_file_refused(&error);
        }
    }
}
