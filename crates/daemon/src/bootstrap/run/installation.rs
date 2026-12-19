//! The installation that systemd loaded for the daemon: its unit file and its drop-in files, each
//! one that only root can change, read as systemd reads them (ROL-044).

use std::path::Path;

use super::{Bootstrap, BootstrapError, io};
use crate::bootstrap::files;
use crate::bootstrap::layout::DAEMON_UNIT;
use crate::bootstrap::legacy::{self, Found, Refusal, UnitFacts};
use crate::bootstrap::machine::Machine;
use crate::bootstrap::setup;

impl Bootstrap {
    /// The installation, from the unit that systemd loaded and its drop-in files. A unit that
    /// changed on the disk since systemd loaded it is refused: its list of drop-in files is that of
    /// the load, and the reload of the bootstrap would apply a file that was not read (U11 final
    /// pass, B4). Each file must be one that only root can change (B6).
    pub(super) fn found(&self, machine: &mut impl Machine) -> Result<Found, BootstrapError> {
        let shown = machine
            .show(DAEMON_UNIT)
            .map_err(io("ask systemd for the daemon unit"))?;
        if shown.needs_reload {
            return Ok(Found::Refused(Refusal::ChangedOnDisk));
        }
        let unit = self.paths.unit(DAEMON_UNIT);
        let facts = if shown.fragment.is_empty() {
            None
        } else if Path::new(&shown.fragment) != unit {
            return Ok(Found::Refused(Refusal::Elsewhere(shown.fragment.into())));
        } else {
            let Some(mut facts) = unit_facts(&unit)? else {
                return Ok(Found::Refused(Refusal::UnitFile(unit)));
            };
            for drop_in in &shown.drop_ins {
                let Some(more) = unit_facts(drop_in)? else {
                    return Ok(Found::Refused(Refusal::UnitFile(drop_in.clone())));
                };
                if let Some(directive) = more.reaches_new_unit {
                    let file = drop_in.clone();
                    return Ok(Found::Refused(Refusal::DropIn { file, directive }));
                }
                facts = facts.with(more);
            }
            Some(facts)
        };
        let update_units = setup::update_units(&self.paths);
        Ok(legacy::classify(
            facts.as_ref(),
            &self.paths,
            update_units,
            &self.user_units,
        ))
    }
}

/// The facts of a unit file or a drop-in file of the daemon; `None` for one that is not a plain
/// file of root that only root can change, in such a folder (U11 final pass, B6).
fn unit_facts(path: &Path) -> Result<Option<UnitFacts>, BootstrapError> {
    match files::read_closed(path, 64 * 1024) {
        Ok(bytes) => Ok(Some(legacy::read_unit(&String::from_utf8_lossy(&bytes)))),
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Ok(None),
        Err(error) => Err(io("read the daemon unit")(error)),
    }
}
