use super::Error;
use crate::config::{home::Home, private_file};

const SELECTED: &str = "wayvnc-selected";

pub(super) struct Selection {
    home: Home,
    committed: bool,
}

pub(super) fn selected(home: &Home) -> bool {
    home.dir().join(SELECTED).exists()
}

impl Selection {
    pub(super) fn start(home: &Home) -> Result<Self, Error> {
        let committed = selected(home);
        private_file::write(home.dir(), SELECTED, b"local app owns screen sharing\n")
            .map_err(|_| Error::Enrolment)?;
        Ok(Self {
            home: home.clone(),
            committed,
        })
    }

    pub(super) fn keep(&mut self) {
        self.committed = true;
    }
}

impl Drop for Selection {
    fn drop(&mut self) {
        if !self.committed && std::fs::remove_file(self.home.dir().join(SELECTED)).is_err() {
            tracing::warn!(
                "The failed screen-sharing selection could not be cleared; remote setup remains blocked."
            );
        }
    }
}

#[cfg(test)]
#[path = "consent_tests.rs"]
mod tests;
