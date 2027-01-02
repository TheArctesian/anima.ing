//! `anima gateway setup` shows the settings of a program for the model address (MGW-015). It
//! writes no file, and the key is never in what it shows.

mod programs;

use serde_json::json;

use self::programs::{Needs, Program};
use super::documents::gateway_upstreams::ModelUpstreamKind as Kind;
use crate::{
    failure::{Failure, Hint},
    hub::Hub,
    invocation::Invocation,
    model_address::{ModelAddressModels, model_address_models},
    output::text::clean,
};

#[derive(Debug, clap::Args)]
pub struct SetupArgs {
    program: Program,
    /// The model to start with. Without it, the first one that the program can use.
    #[arg(long)]
    model: Option<String>,
    /// The port of the model address.
    #[arg(long, default_value_t = 7342)]
    port: u16,
}

/// Who runs a model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Library,
    Anthropic,
    Provider,
}

/// A model of the model address.
#[derive(Debug)]
struct Model {
    name: String,
    /// Of a model of the library. A provider does not give it.
    context: Option<i64>,
    source: Source,
}

impl Model {
    /// A self-hosted model takes chat completions only, and Anthropic takes messages only.
    const fn meets(&self, needs: Needs) -> bool {
        matches!(
            (needs, self.source),
            (Needs::Chat, Source::Library | Source::Provider)
                | (Needs::Responses, Source::Provider)
                | (Needs::Messages, Source::Anthropic | Source::Provider)
        )
    }
}

async fn models(hub: &Hub) -> Result<Vec<Model>, Failure> {
    let upstreams = super::upstreams(hub).await?;
    let cloud = upstreams.into_iter().flat_map(|upstream| {
        let name = upstream.name;
        let source = match upstream.kind {
            Kind::ANTHROPIC => Source::Anthropic,
            _ => Source::Provider,
        };
        (upstream.models.into_iter()).map(move |model| Model {
            name: format!("{name}/{model}"),
            context: None,
            source,
        })
    });
    let library = hub.run::<ModelAddressModels>(model_address_models::Variables);
    let library = library.await?.model_address_models.into_iter();
    let library = library.map(|model| Model {
        name: model.id,
        context: model.anima.context_length,
        source: Source::Library,
    });
    // The names go into commands and steps that the person follows.
    let models = library.chain(cloud).map(|model| Model {
        name: clean(&model.name),
        ..model
    });
    Ok(models.collect())
}

fn refused(message: String, command: &str) -> Failure {
    Failure::Usage {
        message,
        hint: Some(Hint::run(command)),
    }
}

/// The models that the program can use, with the chosen one first.
fn choose(
    mut models: Vec<Model>,
    needs: Needs,
    chosen: Option<&str>,
) -> Result<Vec<Model>, Failure> {
    if let Some(name) = chosen {
        let found = models.iter().position(|model| model.name == name);
        let found = found.ok_or_else(|| {
            let message = format!("No offered model has the name {name}.");
            refused(message, "anima gateway list")
        })?;
        models[..=found].rotate_right(1);
        if !models[0].meets(needs) {
            return Err(Failure::Usage {
                message: format!("This program cannot use {name}."),
                hint: None,
            });
        }
    }
    models.retain(|model| model.meets(needs));
    if models.is_empty() {
        let message = "You offer no model that this program can use.".to_owned();
        return Err(refused(message, "anima gateway offer --help"));
    }
    Ok(models)
}

impl SetupArgs {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let found = models(&invocation.hub()?).await?;
        let models = choose(found, self.program.needs(), self.model.as_deref())?;
        let address = format!("http://127.0.0.1:{}", self.port);
        let shown = self.program.settings(&address, &models);
        let output = invocation.output;
        if output.json() {
            return output.raw(&json!({
                "file": shown.file, "settings": shown.text, "start": shown.start,
            }));
        }
        if let Some(file) = shown.file {
            output.note(format!("Add to {file}:").as_str());
        }
        if !shown.text.is_empty() {
            output.line(&shown.text)?;
        }
        output.note(shown.then);
        output.line(&shown.start)
    }
}

#[cfg(test)]
mod tests {
    use super::{Model, Needs, Source, choose};

    fn model(name: &str, source: Source) -> Model {
        Model {
            name: name.to_owned(),
            context: None,
            source,
        }
    }

    fn all() -> Vec<Model> {
        vec![
            model("qwen", Source::Library),
            model("claude/big", Source::Anthropic),
            model("deep/org/Big", Source::Provider),
        ]
    }

    fn names(needs: Needs, chosen: Option<&str>) -> Option<Vec<String>> {
        let models = choose(all(), needs, chosen).ok()?;
        Some(models.into_iter().map(|model| model.name).collect())
    }

    #[test]
    fn mgw_015_a_program_gets_only_the_models_that_it_can_use() {
        for (needs, wanted) in [
            (Needs::Chat, vec!["qwen", "deep/org/Big"]),
            (Needs::Responses, vec!["deep/org/Big"]),
            (Needs::Messages, vec!["claude/big", "deep/org/Big"]),
        ] {
            assert_eq!(names(needs, None).unwrap(), wanted);
        }
        let chosen = names(Needs::Chat, Some("deep/org/Big")).unwrap();
        assert_eq!(chosen, ["deep/org/Big", "qwen"]);
        assert_eq!(names(Needs::Messages, Some("qwen")), None);
        assert_eq!(names(Needs::Chat, Some("none")), None);
    }
}
