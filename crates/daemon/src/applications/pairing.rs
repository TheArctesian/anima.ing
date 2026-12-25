//! Format the authenticated enrollment for the Hosting owner and journal.
use crate::{
    config::origin::{Origin, Reach},
    hub::link_identity::LinkIdentity,
};

#[derive(Clone)]
pub(super) enum Hub {
    Https {
        journal: String,
        wire: String,
    },
    Link(LinkIdentity),
    #[cfg(target_os = "linux")]
    Worker(String),
}

impl Hub {
    pub(super) async fn enrolled(origin: &Origin) -> Option<Self> {
        match origin.reach() {
            Reach::Https(url) => Some(Self::Https {
                journal: origin.as_text(),
                wire: format!("https://{}:443", url.host_str()?),
            }),
            Reach::LinkSocket(_) => LinkIdentity::observe(origin).await.map(Self::Link),
            Reach::OwnLinkSocket => None,
        }
    }

    pub(super) fn wire(&self) -> &str {
        match self {
            Self::Https { wire, .. } => wire,
            Self::Link(link) => link.origin(),
            #[cfg(target_os = "linux")]
            Self::Worker(origin) => origin,
        }
    }

    pub(super) fn journal(&self) -> &str {
        match self {
            Self::Https { journal, .. } => journal,
            Self::Link(link) => link.origin(),
            #[cfg(target_os = "linux")]
            Self::Worker(origin) => origin,
        }
    }

    pub(super) async fn current(&self) -> bool {
        match self {
            Self::Https { .. } => true,
            Self::Link(link) => link.current().await,
            #[cfg(target_os = "linux")]
            Self::Worker(origin) => crate::runtime::worker_current(origin).await,
        }
    }
}
