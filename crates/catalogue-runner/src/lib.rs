//! Installs, tests and removes a catalogue recipe on a disposable machine (HOST-047, task H37).
//! It reports only: nothing here writes `last_test` of an entry.
#![cfg(unix)]

pub mod disposable;
pub mod engine;
mod memory;
mod prepare;
mod probe;
pub mod report;
pub mod stop;
pub mod trial;
