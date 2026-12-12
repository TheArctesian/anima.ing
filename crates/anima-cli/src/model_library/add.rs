//! `anima model add` (LIBM-004).

use super::documents::{ModelAdd, model_add};
use super::gib;
use crate::failure::Failure;
use crate::hub::{Hub, HubError};
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

pub(crate) type Added = model_add::ModelAddAddLibraryModel;

/// Read repository metadata and save the variants in the library. A machine pull is separate.
pub(crate) async fn repository(
    hub: &Hub,
    repository: String,
    name: Option<String>,
    confirm_untrusted: bool,
) -> Result<Added, HubError> {
    Ok(hub
        .run::<ModelAdd>(model_add::Variables {
            repository,
            name,
            confirm_untrusted,
        })
        .await?
        .add_library_model)
}

#[derive(Debug, clap::Args)]
pub struct AddArgs {
    /// The Hugging Face repository, organisation/name, such as unsloth/Qwen3-8B-GGUF.
    repository: String,
    /// The model name; by default the hub makes one from the repository name.
    /// When a variant with the same tag already exists on that model, its library metadata is replaced.
    #[arg(long)]
    name: Option<String>,
    /// Confirms a repository of an organisation that is not on the trusted list
    /// (`anima model source list`). Its files are not checked by a trusted publisher.
    #[arg(long)]
    untrusted: bool,
}

impl AddArgs {
    /// Prints the variants that the hub stored.
    ///
    /// # Errors
    /// The hub's refusal, for example for an organisation that is not trusted, with no `--untrusted`.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let model = repository(&hub, self.repository, self.name, self.untrusted).await?;
        invocation.output.note("Saved library metadata. Matching tags may have been replaced. No machine download was queued.");
        invocation.output.data(&model, |model| {
            let mut table = Table::new(vec!["ADDRESS", "FORMAT", "SIZE"]);
            for variant in &model.variants {
                table.row(vec![
                    variant.address.as_str().into(),
                    enum_name(&variant.format).into(),
                    gib(variant.size_bytes).into(),
                ]);
            }
            table
        })
    }
}
