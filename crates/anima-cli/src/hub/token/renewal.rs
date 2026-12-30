//! The sign-in of a run that lasts longer than its token: when the hub refuses the token, the
//! one that `anima auth login` or the app stored since then takes over (MCP-001).

use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use super::{Token, TokenKind};

type ReadStored = dyn Fn() -> Option<Token> + Send + Sync;

/// Clones share the token that took over.
#[derive(Clone)]
pub struct Renewal {
    read_stored: Arc<ReadStored>,
    newest: Arc<Mutex<Option<Token>>>,
}

impl Renewal {
    /// `read_stored` gives the token that is stored now; it may block.
    #[must_use]
    pub fn new(read_stored: impl Fn() -> Option<Token> + Send + Sync + 'static) -> Self {
        Self {
            read_stored: Arc::new(read_stored),
            newest: Arc::default(),
        }
    }

    /// The token that took over last; `None` while the first one serves.
    #[must_use]
    pub fn newest(&self) -> Option<Token> {
        self.newest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The stored token, which then takes over; `None` when it is `refused` itself or no login
    /// token. The tools of an API key are chosen from its permissions when the run starts.
    pub async fn after(&self, refused: &Token) -> Option<Token> {
        let read_stored = Arc::clone(&self.read_stored);
        let stored = tokio::task::spawn_blocking(move || read_stored())
            .await
            .ok()
            .flatten()?;
        if stored.kind() != TokenKind::Login || stored.expose() == refused.expose() {
            return None;
        }
        *self.newest.lock().unwrap_or_else(PoisonError::into_inner) = Some(stored.clone());
        Some(stored)
    }
}

impl fmt::Debug for Renewal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Renewal(hidden)")
    }
}
