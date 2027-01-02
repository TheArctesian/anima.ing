//! A local session can outlive its stopped thread. Keep its route in the private
//! runner record so forgetting the thread cannot enable a vendor resume.
use std::{collections::BTreeMap, path::Path};

use agent_threads::{
    control::{ProviderAddress, ThreadRow},
    drive::Program,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Routes(BTreeMap<String, (DateTime<Utc>, Option<String>)>);

impl Routes {
    pub(crate) fn read(home: &Path) -> std::io::Result<Self> {
        let mut record = super::read(&crate::threads::link::folder(home))?;
        // Records written before route retention still have the original rows.
        for saved in record.threads {
            record.routes.remember(&saved.row);
        }
        Ok(record.routes)
    }

    pub(super) fn remember(&mut self, row: &ThreadRow) {
        let (Some(session), Some(ProviderAddress::Local { origin, model })) =
            (&row.session, &row.provider_address)
        else {
            return;
        };
        let program = match row.program {
            Program::ClaudeCode => "claude_code",
            Program::Codex => "codex",
            Program::Grok | Program::Copilot | Program::Opencode => return,
        };
        let key = format!("{program}/{session}");
        if self
            .0
            .get(&key)
            .is_some_and(|(started, _)| *started > row.started)
        {
            return;
        }
        // Managed addresses belong to another relay. Refuse either kind of resume.
        let direct = origin == "http://127.0.0.1:1"
            && row.profile.is_none()
            && daemon_core::wire::SessionReference::valid_local_model(model);
        self.0
            .insert(key, (row.started, direct.then(|| model.clone())));
    }

    pub(crate) fn model(&self, program: &str, session: &str) -> Option<&str> {
        self.0.get(&format!("{program}/{session}"))?.1.as_deref()
    }

    pub(crate) fn allows(&self, program: &str, session: &str, requested: Option<&str>) -> bool {
        match self.0.get(&format!("{program}/{session}")) {
            Some((_, Some(id))) => requested == Some(id.as_str()),
            Some((_, None)) => false,
            None => requested.is_none(),
        }
    }
}
