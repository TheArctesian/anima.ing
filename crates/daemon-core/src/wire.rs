//! The K8 bodies between `anima-daemon` and the hub (MET-012, MET-013, MET-014, MET-017); unknown members are ignored (K8 Section 1).

mod agent_usage;
mod android;
mod batch;
#[path = "wire/batch/directory.rs"]
pub mod directory;
#[path = "wire/batch/storage.rs"]
mod storage;
pub use storage::{FolderMeasurement, FolderPolicy, StorageReport, folder_id};
#[path = "wire/location/report.rs"]
mod location;
pub use location::{LocationFix, LocationReport, LocationSource};
mod batteries;
mod bodies;
mod build_recipes;
mod check;
#[path = "wire/batch/daemon_build.rs"]
mod daemon_build;
mod inventory;
#[path = "wire/batch/keep_awake.rs"]
mod keep_awake;
mod keys;
mod machine_check;
#[path = "wire/batch/network.rs"]
mod network;
mod os_update;
mod refusal;
mod screen_sharing;
mod secrets;
mod sign_ins;
#[cfg(test)]
mod tests;
mod thread_summaries;
pub(crate) mod times;
mod update;
mod work;
pub use anima_applications_wire::configuration as application_configuration;
pub use build_recipes::{BuildRecipes, REPOSITORY_TOKEN, SOURCE_IMAGE_PRIVATE_CHECKOUT};
pub use work::{ContainerFollow, container_follow};

pub use crate::device_key::messages::{
    DeviceKeyRequest, DeviceKeyState, KeyAlgorithm, KeyKind, KeyOffer, KeyState,
};
pub use agent_usage::{BatchAccount, BatchAgentUsage, BatchLimit, BatchModel, BatchSessionDay};
pub use anima_applications_wire::{AdoptedList, AdoptedProject};
pub use batch::container_usage::{
    ContainerCpu, ContainerUsage, ContainerUsageBatch, MAX_CONTAINER_MEMORY, MAX_CONTAINER_USAGE,
};
pub use batch::{
    Announcements, Batch, BatchDrive, BatchGpu, BatchPoint, BatchSeries, DriveKind, GpuVendor,
};
pub use batteries::{BatchBattery, BatteryState};
pub use bodies::{
    DEVICE_NAME_CHARS, EnrolRequest, Enrolled, RenewRequest, Renewed, is_device_name,
};
pub use check::Accepted;
pub use daemon_build::{DaemonBuild, Updater};
pub use inventory::{BatchInventory, BatchTool};
pub use keep_awake::{BatchKeepAwake, KeepAwakeMode, KeepAwakeState};
pub use keys::{
    BatchKeys, FetchedKey, KeyFetch, KeyValue, KeyVersion, KeysCurrent, MAX_KEYS, MAX_VALUE_BYTES,
    PushAccepted, is_key_name, versions_fit,
};
pub use machine_check::{BatchMachineCheck, MachineCheck, MachineCheckId, MachineCheckState};
pub use network::{BatchInterface, BatchInterfaceKind};
pub(crate) use os_update::is_time;
pub use os_update::{
    BatchOsUpdate, BootState, MOST_RESTART_NOTICE, OsChannel, OsUpdateResult, OsUpdateTry,
    RestartHold, RestartNotice, RestartReason, Unattended, UnattendedWindow,
};
pub use refusal::{Refusal, RefusalCode};
pub use screen_sharing::{
    ScreenSharingAsk, VNC_PASSWORD_CHARS, VncOutcome, VncPassword, VncReport,
};
pub use secrets::{CODE_BYTES, CodeHash, DaemonToken, EnrolmentCode, TOKEN_BYTES, TokenHash};
pub use sign_ins::{
    MAX_SIGN_IN_BYTES, MAX_SIGN_IN_COPY, MOST_SIGN_IN_PROGRAMS, SignInBytes, SignInCopy,
    SignInCopyState, SignInCopySwitch, SignInReport, SignInRequest, SignInRequests,
    SignInRequestsPoll, SignInState, SignInText, SignIns, SignInsReceipt, is_one_object,
    is_program_word,
};
pub use thread_summaries::entries::{
    MAX_THREAD_ENTRIES, MAX_THREAD_ENTRY, MAX_THREAD_UPLOAD, ThreadEntry, ThreadUpload,
    ThreadUploadReceipt,
};
pub use thread_summaries::marks::{AskedMarks, MOST_ASKED_MARKS, ThreadMarks};
pub use thread_summaries::sessions::{
    MAX_SESSION_CONTENT, MOST_SESSION_ENTRIES, MOST_SESSION_READS, MOST_SESSION_REFERENCES,
    SessionContent, SessionContentState, SessionRead, SessionReads, SessionReadsPoll,
    SessionReference, SessionReferences, SessionReferencesReceipt, after_sequence,
};
pub use thread_summaries::{
    THREAD_PROGRAMS, ThreadSummaries, ThreadSummariesReceipt, ThreadSummary, ThreadSummaryReceipt,
};
pub use update::{
    BatchUpdate, MAX_RECORD_BYTES, MAX_SIGNATURE_BYTES, MAX_TRIES, ReleaseRecord, TryCause,
    TryResult, UpdateInstruction, UpdateRequest, UpdateTry,
};
pub use work::model::Bandwidth;
pub use work::{
    ADMISSION_HUB_SECONDS, ADMISSION_LOCAL_SECONDS, ADMISSION_PARAMETER_BYTES,
    ADMISSION_QUEUE_SECONDS, ADMISSION_REPORT_SECONDS, ADMISSION_WORK_SECONDS, AdmissionPort,
    AdoptedApply, AdoptedVerb, ApplicationAdmission, ApplicationAdmissionPassed, ApplicationApply,
    ApplicationBack, ApplicationHealth, ApplicationRemove, COMPOSE_FILE, CatalogueOverrideApply,
    Claim, Cleanup, ContainerAction, ContainerVerb, CopyOutcome, DockerPrune, ENVIRONMENT_FILE,
    FileHash, FoundEntry, Free, Freed, Held, HostWork, Lease, Limits, LoadEntry, LogPart,
    MAX_LOG_PART_BYTES, MODEL_TYPES, ModelOutcome, ModelState, OFFER_AGE_SECONDS,
    OVERRIDE_APPLY_SECONDS, Progress, PruneMember, PublicPort, Removed, Reported, SecretRequest,
    ServerLoads, StopOrder, StopReason, Switch, WorkArchitecture, WorkJob, WorkKind, WorkOs,
    WorkReport, WorkRepository, WorkResult, WorkState, WorkType,
};
