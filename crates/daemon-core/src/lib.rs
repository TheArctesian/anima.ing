//! Daemon logic with no I/O, shared by the hub and the device daemon (MET-014, MET-016, CAP-028,
//! AIS-018).

pub mod agent_usage;
pub mod device_screen;
pub mod hardware;
pub mod inventory;
pub mod model_work;
pub mod phone_selection;
pub mod points;
pub mod readings;
pub mod wire;
pub mod work;
pub mod work_repositories;

pub mod artifact;
pub mod source_jobs;
