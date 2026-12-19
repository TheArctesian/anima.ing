//! What a Compose file from the hub may have (HOST-028; contract K10 Section 6.4.4).
//! It runs nothing, opens no file and reaches no machine; a refusal is a fixed code and the position of a service, never text of the file.

mod declared;
pub mod forms;
mod keys;
mod mounts;
pub use mounts::GRAPHICS_DEVICES;
mod project;
pub mod published;
mod variables;
mod yaml;

#[cfg(test)]
mod tests;

pub use variables::{Variables, referenced};
pub use yaml::Node;

/// The most bytes of a Compose file.
pub const LARGEST_FILE: usize = 256 * 1024;
/// The most bytes of an environment file.
pub const LARGEST_ENVIRONMENT: usize = 64 * 1024;

/// What the rules need to know of the machine. The administrator sets each at the machine;
/// the hub gives its own copy only to show a refusal early.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// "Open to the network": a file may publish a port on each address of the machine.
    pub open_to_network: bool,
    /// The prefixes of the labels that a file may set. Empty after the install.
    pub label_prefixes: Vec<String>,
    /// "Graphics processors" (version 0.11): a file may give a service the graphics processors
    /// of the machine. Off after the install.
    pub graphics_processors: bool,
}

/// The fixed code of the rule that a file breaks (K10 Section 7, `rule`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    KeyNotPermitted,
    ValueNotPermitted,
    VariableNotPermitted,
    NameNotPermitted,
    TooLarge,
    YamlNotPermitted,
    ImageNotPermitted,
    PortNotPermitted,
    MountNotPermitted,
    LabelNotPermitted,
    LimitNotPermitted,
}

impl Rule {
    /// The code as the contract writes it.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::KeyNotPermitted => "key_not_permitted",
            Self::ValueNotPermitted => "value_not_permitted",
            Self::VariableNotPermitted => "variable_not_permitted",
            Self::NameNotPermitted => "name_not_permitted",
            Self::TooLarge => "too_large",
            Self::YamlNotPermitted => "yaml_not_permitted",
            Self::ImageNotPermitted => "image_not_permitted",
            Self::PortNotPermitted => "port_not_permitted",
            Self::MountNotPermitted => "mount_not_permitted",
            Self::LabelNotPermitted => "label_not_permitted",
            Self::LimitNotPermitted => "limit_not_permitted",
        }
    }
}

/// Why a file is refused. No variant holds text of the file (K10 Section 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// `file_not_permitted`: the rule, and the position of the service in the file, from 0;
    /// `None` for a rule of the top level.
    #[error("the file breaks the rule {} (service {service:?})", rule.code())]
    File { rule: Rule, service: Option<usize> },
    /// `not_at_machine`: the file needs a setting that is off at the machine.
    #[error("the file needs a setting that is off at the machine (service {service:?})")]
    NotAtMachine { service: Option<usize> },
}

impl Refusal {
    pub(crate) const fn top(rule: Rule) -> Self {
        Self::File {
            rule,
            service: None,
        }
    }

    pub(crate) const fn of(rule: Rule, service: usize) -> Self {
        Self::File {
            rule,
            service: Some(service),
        }
    }
}

/// A Compose file that passed each rule, with its variables filled.
#[derive(Clone, PartialEq, Eq)]
pub struct Checked {
    /// The file as a tree, after the variables are filled.
    pub document: Node,
    /// The file as a tree before the variables are filled: the values that its author wrote,
    /// which no environment file changes.
    pub unfilled: Node,
}

/// The tree holds values of the environment file, which are secret: `{:?}` shows none.
impl std::fmt::Debug for Checked {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Checked").finish_non_exhaustive()
    }
}

/// Checks `file` with `environment` as the one source of its variables.
///
/// # Errors
/// The [`Refusal`] of the first rule that the file breaks.
pub fn check(file: &str, environment: &str, settings: &Settings) -> Result<Checked, Refusal> {
    checked(file, environment, Some(settings))
}

/// Verify files without assuming the local network and label settings of the target machine.
///
/// # Errors
/// A file violates a rule that applies on every machine.
pub fn check_portable(file: &str, environment: &str) -> Result<(), Refusal> {
    checked(file, environment, None).map(drop)
}

/// The services and the ports past the machine of a file that passes each rule that applies on
/// every machine (HOST-008).
///
/// # Errors
/// A file violates a rule that applies on every machine.
pub fn published(file: &str, environment: &str) -> Result<published::Published, Refusal> {
    checked(file, environment, None).map(|checked| published::read(&checked.document))
}

/// Read a bounded Compose document before applying the Hosting rules.
///
/// # Errors
/// The document exceeds the file limit or uses unsupported YAML syntax.
pub fn read_document(file: &str) -> Result<Node, Refusal> {
    if file.len() > LARGEST_FILE {
        return Err(Refusal::top(Rule::TooLarge));
    }
    yaml::read(file)
}

fn checked(file: &str, environment: &str, settings: Option<&Settings>) -> Result<Checked, Refusal> {
    if environment.len() > LARGEST_ENVIRONMENT {
        return Err(Refusal::top(Rule::TooLarge));
    }
    let document = read_document(file)?;
    keys::permitted(&document)?;
    let values = Variables::parse(environment)?;
    let unfilled = document.clone();
    let document = variables::filled(document, &values)?;
    keys::permitted(&document)?;
    project::checked(&document, settings)?;
    Ok(Checked { document, unfilled })
}
