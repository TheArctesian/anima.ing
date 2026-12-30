//! The shipped recipes and the static test of each recipe (HOST-047, R-300).
//! The test reaches no machine, and each failure is a fixed code with the recipe's identifier, never text of a file.

mod addresses;
mod database;
pub mod entry;
mod environment;
mod example;
mod fields;
mod file;
mod folder;
pub mod gpu;
mod lifecycle;
pub mod linuxserver;
pub mod overrides;
pub mod postgresql;
mod privileges;
mod shipped;
mod shown;
mod sign_in;

#[cfg(test)]
mod tests;

pub use environment::environment_file;
pub use folder::{ReadError, read};
pub use lifecycle::replacements;
pub use privileges::Privilege;
pub use shipped::shipped;

use entry::{Entry, MachineTest};

/// The ports of Anima on a machine, which no recipe publishes (SF-252).
pub const ANIMA_PORTS: [u16; 4] = [4822, 8443, 41641, 3478];

/// The texts of one recipe folder. A file that is not in the folder is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recipe {
    /// The name of the folder, which is the identifier of the entry.
    pub folder: String,
    pub entry: Option<String>,
    pub compose: Option<String>,
    pub environment: Option<String>,
    /// The GPU forms of the folder, in the order of [`gpu::Backend::ALL`] (task H280).
    pub gpu_forms: Vec<gpu::GpuForm>,
}

/// The fixed code of one failure of the static test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Code {
    /// The entry file is not there, is not JSON, or has a key or a form that is not permitted.
    EntryNotReadable,
    /// The identifier is not a name, or is not the name of the folder.
    IdNotPermitted,
    /// A text field or the list of tags is empty.
    FieldEmpty,
    /// An address is not `https://`, or a file address is not the fixed name in the folder.
    AddressNotPermitted,
    /// The Compose file or the example environment file is not in the folder.
    FileNotFound,
    /// A date is not `YYYY-MM-DD`.
    DateNotPermitted,
    /// An image is not `repository@sha256:<64 hex digits>`.
    ImageNotPinned,
    /// A service of the Compose file has an image that the list of the entry does not give.
    ImageNotListed,
    /// The list of the entry gives an image that no service of the Compose file has.
    ImageNotUsed,
    /// The rules of a Compose file (task H28) refuse the file with the settings of its marks.
    ComposeRefused(compose_rules::Refusal),
    /// The file passes the default rules, so a mark is not needed.
    MarkNotNeeded,
    /// The ports on each address of the machine are not the ports of the `network-port` marks.
    MarkNotMatched,
    /// A mark for which no rule exists yet (R-247 for the socket of the engine).
    MarkNotPermitted(entry::Mark),
    /// The test of a machine is not complete.
    TestNotComplete,
    /// A top-level volume has no kind of copy, or a described volume is not in the file.
    VolumeNotDescribed,
    /// The example environment file has a value for a secret.
    SecretInExample,
    /// A generated variable is not marked "generated at install" with no value, or the reverse.
    GeneratedNotMarked,
    /// A length of `generated_bytes` is for a variable that is not generated, or is not 16 to
    /// 64 bytes (task H283).
    GeneratedLengthNotPermitted,
    /// A variable that the entry shows one time is not generated, or its label is not a short
    /// plain text (OD-HOST-127, task H288).
    ShownNotPermitted,
    /// The last test on a machine failed: the entry leaves the list.
    MachineTestFailed,
    /// The fields about a database are not complete: a server of kind `database`, or the
    /// need of an application (its variables, each generated at install).
    DatabaseNotDescribed,
    /// A database server publishes a port on the machine (Section 14.1 of the proposal).
    DatabasePortPublished,
    /// The image, a published port or its address is a variable, which the install could
    /// change after the static test (SF-226).
    VariableNotPermitted,
    /// The Compose file gives a variable whose name marks a secret a value that is not one
    /// variable (SF-225).
    SecretInFile,
    /// A service keeps rights that it does not need, or changes its code at the start
    /// (SF-224).
    PrivilegeNotPermitted(Privilege),
    /// A stream of the entry is not a published port of the file with each of its protocols.
    StreamNotPublished,
    /// An optional part is not a device below `/dev/`.
    OptionalNotPermitted,
    /// An entry of the class `shell` has no credential that the install makes, or a port on
    /// the network (OD-HOST-54).
    ShellNotContained,
    /// A published port of the machine is a port of Anima (SF-252).
    AnimaPortPublished,
    /// A reviewed slot cannot be bound to its claimed portable recipe field.
    OverrideManifestNotPermitted,
    /// A generated entry does not give its review state (SF-255).
    NotReviewed,
    /// The review names no person: an empty name, an agent, a session or a program.
    ReviewerNotPermitted,
    /// The needs or the paid hosting of the entry have a zero, an empty text or video memory
    /// with no graphics processor, or a generated entry gives them (HOST-058, HOST-059).
    PlacementNotDescribed,
    /// The folder has a GPU form, and the needs of the entry name no graphics processor (task
    /// H280).
    GpuFormNotPermitted,
    /// The GPU form passes with "Graphics processors" off: it is not a GPU form.
    GpuFormNotNeeded(gpu::Backend),
    /// The services or the published ports of the GPU form are not those of `compose.yaml`.
    GpuFormNotMatched(gpu::Backend),
    /// A finding of the GPU form of this backend.
    InGpuForm(gpu::Backend, Box<Code>),
    /// A variable of `addresses` is not a line of the example file with a value of its form, is
    /// generated, or fills no value of the Compose file (HOST-063, task H312).
    AddressesNotPermitted,
    /// An image gives no platform, a platform twice, or one that is not `os/architecture` or
    /// `os/architecture/variant` (HOST-064, task H314).
    PlatformsNotDescribed,
    /// The revision is absent or 0 (HOST-065, task H316).
    RevisionNotPermitted,
    /// The deprecation names the entry itself or a text that is not a name, or its note is not
    /// short plain text (HOST-065).
    DeprecatedNotPermitted,
    /// The replacement of a deprecated entry is not an entry of the catalogue, or is deprecated
    /// too: a finding of [`replacements`], which reads the whole catalogue.
    ReplacementNotPermitted,
    /// A version has two notes or is not one word, or a note is not plain text of 1 to 300
    /// characters (HOST-057).
    VersionNotesNotPermitted,
    /// An entry that a person wrote does not say how a person first signs in; or the note is not
    /// short plain text, the value is not in `shown_once`, or the log is not of a service of the
    /// file (HOST-072, task H324).
    SignInNotDescribed,
    /// The tag of the main image does not name the version of the entry (HOST-073, task H325).
    VersionNotMatched,
}

impl Code {
    /// The code as the report writes it.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::EntryNotReadable => "entry_not_readable",
            Self::IdNotPermitted => "id_not_permitted",
            Self::FieldEmpty => "field_empty",
            Self::AddressNotPermitted => "address_not_permitted",
            Self::FileNotFound => "file_not_found",
            Self::DateNotPermitted => "date_not_permitted",
            Self::ImageNotPinned => "image_not_pinned",
            Self::ImageNotListed => "image_not_listed",
            Self::ImageNotUsed => "image_not_used",
            Self::ComposeRefused(_) => "compose_refused",
            Self::MarkNotNeeded => "mark_not_needed",
            Self::MarkNotMatched => "mark_not_matched",
            Self::MarkNotPermitted(_) => "mark_not_permitted",
            Self::TestNotComplete => "test_not_complete",
            Self::VolumeNotDescribed => "volume_not_described",
            Self::SecretInExample => "secret_in_example",
            Self::GeneratedNotMarked => "generated_not_marked",
            Self::GeneratedLengthNotPermitted => "generated_length_not_permitted",
            Self::ShownNotPermitted => "shown_not_permitted",
            Self::MachineTestFailed => "machine_test_failed",
            Self::DatabaseNotDescribed => "database_not_described",
            Self::DatabasePortPublished => "database_port_published",
            Self::VariableNotPermitted => "variable_not_permitted",
            Self::SecretInFile => "secret_in_file",
            Self::PrivilegeNotPermitted(_) => "privilege_not_permitted",
            Self::StreamNotPublished => "stream_not_published",
            Self::OptionalNotPermitted => "optional_not_permitted",
            Self::ShellNotContained => "shell_not_contained",
            Self::AnimaPortPublished => "anima_port_published",
            Self::OverrideManifestNotPermitted => "override_manifest_not_permitted",
            Self::NotReviewed => "not_reviewed",
            Self::ReviewerNotPermitted => "reviewer_not_permitted",
            Self::PlacementNotDescribed => "placement_not_described",
            Self::GpuFormNotPermitted => "gpu_form_not_permitted",
            Self::GpuFormNotNeeded(_) => "gpu_form_not_needed",
            Self::GpuFormNotMatched(_) => "gpu_form_not_matched",
            Self::InGpuForm(_, code) => code.code(),
            Self::AddressesNotPermitted => "addresses_not_permitted",
            Self::PlatformsNotDescribed => "platforms_not_described",
            Self::RevisionNotPermitted => "revision_not_permitted",
            Self::DeprecatedNotPermitted => "deprecated_not_permitted",
            Self::ReplacementNotPermitted => "replacement_not_permitted",
            Self::VersionNotesNotPermitted => "version_notes_not_permitted",
            Self::SignInNotDescribed => "sign_in_not_described",
            Self::VersionNotMatched => "version_not_matched",
        }
    }

    /// The fixed second part of a code: the rule of a refused Compose file, the mark, or the
    /// privilege.
    #[must_use]
    pub fn detail(&self) -> Option<&'static str> {
        match self {
            Self::ComposeRefused(compose_rules::Refusal::File { rule, .. }) => Some(rule.code()),
            Self::ComposeRefused(compose_rules::Refusal::NotAtMachine { .. }) => {
                Some("not_at_machine")
            }
            Self::MarkNotPermitted(mark) => Some(entry::mark_name(mark)),
            Self::PrivilegeNotPermitted(privilege) => Some(privilege.code()),
            Self::GpuFormNotNeeded(backend) | Self::GpuFormNotMatched(backend) => {
                Some(backend.name())
            }
            Self::InGpuForm(_, code) => code.detail(),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The name of the recipe folder.
    pub recipe: String,
    pub code: Code,
}

impl std::fmt::Display for Finding {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.recipe)?;
        if let Code::InGpuForm(backend, _) = &self.code {
            write!(formatter, " ({})", backend.file())?;
        }
        write!(formatter, ": {}", self.code.code())?;
        match self.code.detail() {
            Some(detail) => write!(formatter, " ({detail})"),
            None => Ok(()),
        }
    }
}

/// The static test of one recipe: each failure, or none for a recipe that may be listed.
#[must_use]
pub fn check(recipe: &Recipe) -> Vec<Finding> {
    codes(recipe)
        .into_iter()
        .map(|code| Finding {
            recipe: recipe.folder.clone(),
            code,
        })
        .collect()
}

/// The ports of the machine that the Compose file of `recipe` publishes, on any address, each
/// once; none for a file that the rules of a Compose file refuse.
#[must_use]
pub fn published(recipe: &Recipe) -> Vec<u16> {
    let (Some(compose), Some(environment)) = (&recipe.compose, &recipe.environment) else {
        return Vec::new();
    };
    let settings = compose_rules::Settings {
        open_to_network: true,
        label_prefixes: Vec::new(),
        graphics_processors: true,
    };
    compose_rules::check(compose, environment, &settings)
        .map_or_else(|_| Vec::new(), |checked| file::published(&checked.unfilled))
}

/// `compose.yaml` and each GPU form; each image of the entry is used by one of them, and the
/// main image of each names the version.
fn compose_files(entry: &Entry, recipe: &Recipe, compose: &str, environment: &str) -> Vec<Code> {
    let anima = &entry.anima;
    let plain = file::check(anima, compose, environment, false);
    let mut used = plain.used.clone();
    let mut codes = plain.codes.clone();
    let mut versioned = !plain.passed || file::version_matched(entry, &plain.used);
    for form in &recipe.gpu_forms {
        let (found, form_used) = gpu::check(anima, &plain, form, environment);
        codes.extend(found);
        versioned &= form_used.is_empty() || file::version_matched(entry, &form_used);
        used.extend(form_used);
    }
    codes.extend(gpu::permitted(anima, &recipe.gpu_forms));
    if plain.passed && !file::each_image_used(anima, &used) {
        codes.push(Code::ImageNotUsed);
    }
    if !versioned {
        codes.push(Code::VersionNotMatched);
    }
    let services = plain.passed.then_some(plain.services.as_slice());
    codes.extend(sign_in::check(anima, services));
    codes
}

fn codes(recipe: &Recipe) -> Vec<Code> {
    let Some(entry) = recipe
        .entry
        .as_deref()
        .and_then(|text| serde_json::from_str::<Entry>(text).ok())
    else {
        return vec![Code::EntryNotReadable];
    };
    let mut codes = fields::check(&entry, &recipe.folder);
    codes.extend(lifecycle::check(&entry));
    codes.extend(database::check(&entry.anima));
    if matches!(entry.anima.last_test, MachineTest::Failed { .. }) {
        codes.push(Code::MachineTestFailed);
    }
    let (Some(compose), Some(environment)) = (&recipe.compose, &recipe.environment) else {
        codes.push(Code::FileNotFound);
        return codes;
    };
    codes.extend(example::check(environment, &entry.anima.generated));
    codes.extend(example::lengths(
        &entry.anima.generated,
        &entry.anima.generated_bytes,
    ));
    codes.extend(shown::check(
        &entry.anima.generated,
        &entry.anima.shown_once,
    ));
    codes.extend(addresses::check(&entry.anima, compose, environment));
    codes.extend(compose_files(&entry, recipe, compose, environment));
    if !entry.anima.override_slots.is_empty()
        && overrides::validate_recipe(&entry.anima, compose, environment).is_err()
    {
        codes.push(Code::OverrideManifestNotPermitted);
    }
    codes
}
