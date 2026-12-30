//! Why `anima-daemon install` did not install, and the exit status that tells the app so (HMD-055).

use std::io;
use std::path::PathBuf;

use daemon_core::install_fault::InstallFault;

use super::super::folders::FolderError;
use super::super::plan::PlanError;
use super::super::ready::NotReady;
use super::super::render::RenderError;
use super::super::session::NoSessionBus;
use super::super::token_file::SystemTokenError;
use crate::token_store::TokenStoreError;

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("{0}")]
    Plan(#[from] PlanError),
    #[error("{0}")]
    Program(#[from] RenderError),
    #[error("the daemon's own file: {0}")]
    Binary(io::Error),
    #[error(
        "{} is under {root}, which the unit's sandbox hides from the daemon: move the binary out of {root} (for example to /usr/local/bin) and install again",
        program.display()
    )]
    Hidden {
        program: PathBuf,
        root: &'static str,
    },
    #[error("{0}")]
    Folder(#[from] FolderError),
    #[error("{0}")]
    NotReady(#[from] NotReady),
    #[error("{0}")]
    NoSessionBus(#[from] NoSessionBus),
    #[error("{0}")]
    SystemToken(#[from] SystemTokenError),
    #[error("the token store: {0}")]
    Token(#[from] TokenStoreError),
    #[error("reading {}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("writing {}: {source}", path.display())]
    Write { path: PathBuf, source: io::Error },
    #[error("{program} {} did not succeed", args.join(" "))]
    Step {
        program: &'static str,
        args: Vec<String>,
    },
    #[error("{program} did not complete: {source}")]
    Run {
        program: &'static str,
        source: io::Error,
    },
}

impl InstallError {
    /// The exit status that tells the app why (HMD-055).
    #[must_use]
    pub fn fault(&self) -> InstallFault {
        match self {
            Self::NotReady(NotReady::NotEnrolled | NotReady::SystemNotEnrolled { .. }) => {
                InstallFault::NoSignIn
            }
            Self::NotReady(NotReady::Expired | NotReady::SystemExpired { .. }) => {
                InstallFault::SignInExpired
            }
            Self::Token(TokenStoreError::Corrupt)
            | Self::NotReady(NotReady::SystemTokenCorrupt) => InstallFault::SignInUnreadable,
            Self::Token(_) | Self::SystemToken(_) => InstallFault::SignInStore,
            Self::Write { .. } => InstallFault::Unit,
            Self::NoSessionBus(_) | Self::Step { .. } | Self::Run { .. } => {
                InstallFault::ServiceManager
            }
            Self::Plan(_)
            | Self::Program(_)
            | Self::Binary(_)
            | Self::Hidden { .. }
            | Self::Folder(_)
            | Self::Read { .. }
            | Self::NotReady(
                NotReady::OtherHome { .. } | NotReady::MissingAccount | NotReady::TokenOwner,
            ) => InstallFault::Place,
        }
    }
}
