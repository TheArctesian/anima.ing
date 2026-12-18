//! The fixed modes of the binary that the first argument names. Each runs before any async runtime
//! or thread and never returns.

/// Runs the fixed mode that the first argument names, if any; returns when it names none.
pub fn dispatch() {
    anima_daemon::readers::mobile::dispatch();
    // `anima-daemon bootstrap` (task U28) runs as root.
    #[cfg(target_os = "linux")]
    anima_daemon::bootstrap::dispatch();
    #[cfg(unix)]
    anima_daemon::model::modes::dispatch();
}
