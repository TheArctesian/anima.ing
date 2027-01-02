//! The model gateway GraphQL part (K1; MGW-016, MGW-018, MGW-022). To connect a provider takes its
//! key and sends prompts to it, so only a signed-in person does it. No answer holds a key (LOG-007).

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Context, Enum, InputObject, Object, Result};
use chrono::{DateTime, Utc};
use zeroize::Zeroizing;

use super::{
    ModelGateway, Who,
    connection::{Connecting, Connection, Error, all},
    reading::Fault,
    upstream::{Refusal, Upstream},
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    fleet::{
        access::{Authenticated, operator_only},
        events::{ActorKind, ClientAddr, Operator},
    },
};

/// The most names that `modelUpstreamCatalogue` gives.
const MOST_NAMES: usize = 200;

/// The kinds of a model provider (MGW-019).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum ModelUpstreamKind {
    /// Any provider with the API of `OpenAI`.
    OpenaiCompatible,
    Anthropic,
    /// Amazon Bedrock, in an account of the person.
    Bedrock,
    /// Microsoft Foundry, in an account of the person.
    Foundry,
}

#[derive(InputObject)]
pub struct ConnectModelUpstreamInput {
    /// The first part of the name of each model: `name/model`. 1 to 32 small letters, digits and hyphens.
    name: String,
    kind: ModelUpstreamKind,
    /// The base address for `OPENAI_COMPATIBLE`, the region for `BEDROCK`, the resource name for
    /// `FOUNDRY`. Empty for `ANTHROPIC`.
    #[graphql(default)]
    place: String,
    #[graphql(secret)]
    key: String,
    /// The person agrees that prompts go through this hub to the provider (MGW-022). Must be true.
    agreed: bool,
}

/// K1 `ModelUpstream`.
pub struct ModelUpstream(Connection);

#[Object]
impl ModelUpstream {
    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn kind(&self) -> ModelUpstreamKind {
        match self.0.upstream {
            Upstream::OpenAiCompatible { .. } => ModelUpstreamKind::OpenaiCompatible,
            Upstream::Anthropic => ModelUpstreamKind::Anthropic,
            Upstream::Bedrock { .. } => ModelUpstreamKind::Bedrock,
            Upstream::Foundry { .. } => ModelUpstreamKind::Foundry,
        }
    }

    /// The base address, the region or the resource name; empty for `ANTHROPIC`.
    async fn place(&self) -> &str {
        self.0.upstream.stored().1
    }

    /// The models that programs see, by their names at the provider.
    async fn models(&self) -> &[String] {
        &self.0.models
    }

    async fn agreed_at(&self) -> DateTime<Utc> {
        self.0.agreed_at
    }

    async fn connected_at(&self) -> DateTime<Utc> {
        self.0.connected_at
    }
}

/// The signed-in person who decides `root`: never an API key and never a declared agent.
fn person(ctx: &Context<'_>, root: &'static str) -> Result<Who> {
    operator_only(ctx, root)?;
    let operator = schema_dependency::<Operator>(ctx)?.clone();
    if operator.actor.kind() == ActorKind::User {
        return Ok((operator, *schema_dependency::<ClientAddr>(ctx)?));
    }
    Err(coded(
        "Only a person decides about a model provider.",
        ErrorCode::Forbidden,
    ))
}

fn upstream(kind: ModelUpstreamKind, place: &str) -> Result<Upstream> {
    let made = match kind {
        ModelUpstreamKind::OpenaiCompatible => Upstream::openai_compatible(place),
        ModelUpstreamKind::Anthropic => Ok(Upstream::Anthropic),
        ModelUpstreamKind::Bedrock => Upstream::bedrock(place),
        ModelUpstreamKind::Foundry => Upstream::foundry(place),
    };
    made.map_err(|refusal| {
        let message = match refusal {
            Refusal::Region => "Use the name of an AWS region, for example us-east-1.",
            Refusal::Resource => "Use the name of the Foundry resource, without the address.",
            Refusal::Base | Refusal::Kind => "Use an address such as https://api.example.com/v1.",
        };
        invalid(&[FieldError::new("place", message)])
    })
}

fn refused(error: Error) -> async_graphql::Error {
    let field = match &error {
        Error::Name => "name",
        Error::NotAgreed => "agreed",
        Error::Models => "models",
        Error::Key(_) | Error::Provider(Fault::Key) => "key",
        Error::NameTaken | Error::KeyElsewhere => {
            return coded(error.to_string(), ErrorCode::Conflict);
        }
        Error::Unknown | Error::Provider(Fault::NoList) => {
            return coded(error.to_string(), ErrorCode::NotFound);
        }
        Error::Provider(Fault::Unreachable | Fault::Unavailable) => {
            return coded(error.to_string(), ErrorCode::Unavailable);
        }
        Error::Sealing(_) | Error::Trail(_) | Error::Database(_) => return internal(error),
    };
    invalid(&[FieldError::new(field, error.to_string())])
}

#[derive(Default)]
pub struct Query;

#[Object(name = "ModelGatewayQuery")]
impl Query {
    /// The connected model providers, by name.
    #[graphql(guard = "Authenticated")]
    async fn model_upstreams(&self, ctx: &Context<'_>) -> Result<Vec<ModelUpstream>> {
        let connections = all(pool(ctx)?).await.map_err(refused)?;
        Ok(connections.into_iter().map(ModelUpstream).collect())
    }

    /// The models that the provider has now and that contain `search`: at most 200, by name. The
    /// hub asks the provider. For a signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn model_upstream_catalogue(
        &self,
        ctx: &Context<'_>,
        name: String,
        #[graphql(default)] search: String,
    ) -> Result<Vec<String>> {
        person(ctx, "modelUpstreamCatalogue")?;
        let gateway = schema_dependency::<ModelGateway>(ctx)?;
        let models = gateway.models(&name).await.map_err(refused)?;
        let wanted = search.trim().to_lowercase();
        let found = |model: &String| model.to_lowercase().contains(&wanted);
        Ok(models.into_iter().filter(found).take(MOST_NAMES).collect())
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "ModelGatewayMutation")]
impl Mutation {
    /// Asks the provider with the key, then keeps the key sealed in this hub. `OpenRouter` says
    /// whether it knows the key. A different provider that gives its models to anyone, or gives no
    /// list, does not show a wrong key here. For a signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn connect_model_upstream(
        &self,
        ctx: &Context<'_>,
        input: ConnectModelUpstreamInput,
    ) -> Result<ModelUpstream> {
        let who = person(ctx, "connectModelUpstream")?;
        let key = Zeroizing::new(input.key);
        let asked = Connecting {
            name: &input.name,
            upstream: upstream(input.kind, &input.place)?,
            key: &key,
            agreed: input.agreed,
        };
        let gateway = schema_dependency::<ModelGateway>(ctx)?;
        let made = gateway.connect(asked, &who).await;
        made.map(ModelUpstream).map_err(refused)
    }

    /// Replaces the models that programs see: at most 200, by their names at the provider. For a
    /// signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn set_model_upstream_models(
        &self,
        ctx: &Context<'_>,
        name: String,
        models: Vec<String>,
    ) -> Result<ModelUpstream> {
        let who = person(ctx, "setModelUpstreamModels")?;
        let gateway = schema_dependency::<ModelGateway>(ctx)?;
        let offered = gateway.offer((&name, models), &who).await;
        offered.map(ModelUpstream).map_err(refused)
    }

    /// Forgets the provider and its key, and returns its name. The key works until the person
    /// deletes it at the provider. For a signed-in person, never an API key (D-23).
    #[graphql(guard = "Authenticated")]
    async fn disconnect_model_upstream(&self, ctx: &Context<'_>, name: String) -> Result<String> {
        let who = person(ctx, "disconnectModelUpstream")?;
        let gateway = schema_dependency::<ModelGateway>(ctx)?;
        let gone = gateway.disconnect(&name, &who).await;
        gone.map(|()| name).map_err(refused)
    }
}
