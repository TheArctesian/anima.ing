//! Where a cloud model answers: the host that a kind of upstream fixes, and the forms of API
//! that it takes there (MGW-019 to MGW-021). Pure: it resolves no name and holds no key.

use reqwest::Url;

const MAX_BASE: usize = 300;
const MAX_LABEL: usize = 63;

const OPENAI_COMPATIBLE: &str = "openai_compatible";
const ANTHROPIC: &str = "anthropic";
const BEDROCK: &str = "bedrock";
const FOUNDRY: &str = "foundry";

const OPENROUTER: &str = "openrouter.ai";

/// The form of a request. The gateway never changes one form to a different one (MGW-021).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    ChatCompletions,
    Responses,
    Messages,
}

impl Form {
    pub const ALL: [Self; 3] = [Self::ChatCompletions, Self::Responses, Self::Messages];

    /// Its name in the record of use and in the list of models.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ChatCompletions => "chat_completions",
            Self::Responses => "responses",
            Self::Messages => "messages",
        }
    }

    const fn openai_path(self) -> Option<&'static str> {
        match self {
            Self::ChatCompletions => Some("chat/completions"),
            Self::Responses => Some("responses"),
            Self::Messages => None,
        }
    }

    /// Below the base of a compatible provider, which can take each form there.
    const fn compatible_path(self) -> &'static str {
        match self {
            Self::ChatCompletions => "chat/completions",
            Self::Responses => "responses",
            Self::Messages => "messages",
        }
    }
}

/// The start of the path of a model in the forms of `OpenAI`. Bedrock serves each model under only
/// one of the two and refuses the other; the other upstreams have one path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BedrockPath {
    #[default]
    V1,
    OpenAiV1,
}

impl BedrockPath {
    const fn as_str(self) -> &'static str {
        match self {
            Self::V1 => "v1",
            Self::OpenAiV1 => "openai/v1",
        }
    }
}

/// The header that carries the key of an upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyHeader {
    Bearer,
    XApiKey,
}

/// Fixed words: never the address that was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the address is not https://host[:port][/path]")]
    Base,
    #[error("the region is not the name of an AWS region")]
    Region,
    #[error("the resource is not the name of a Foundry resource")]
    Resource,
    #[error("the kind of the upstream is not known")]
    Kind,
}

/// One place that answers requests for cloud models, as the operator gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Upstream {
    /// `base` ends before `/chat/completions`, as the providers write it.
    OpenAiCompatible {
        base: Url,
    },
    Anthropic,
    Bedrock {
        region: String,
    },
    Foundry {
        resource: String,
    },
}

impl Upstream {
    /// # Errors
    /// [`Refusal::Base`] for an address that is not plain `https`.
    pub fn openai_compatible(base: &str) -> Result<Self, Refusal> {
        let base = base.trim();
        let mut url = Url::parse(base)
            .ok()
            .filter(|_| base.len() <= MAX_BASE)
            .ok_or(Refusal::Base)?;
        let plain = url.scheme() == "https"
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none();
        if !plain {
            return Err(Refusal::Base);
        }
        let path = format!("{}/", url.path().trim_end_matches('/'));
        url.set_path(&path);
        // The parser can make an address longer, and a stored address is checked again when read.
        if url.as_str().len() > MAX_BASE {
            return Err(Refusal::Base);
        }
        Ok(Self::OpenAiCompatible { base: url })
    }

    /// # Errors
    /// [`Refusal::Region`] for a text that could name a different host.
    pub fn bedrock(region: &str) -> Result<Self, Refusal> {
        let region = region.trim();
        let parts = region.split('-').count();
        if !label(region) || !(3..=4).contains(&parts) {
            return Err(Refusal::Region);
        }
        Ok(Self::Bedrock {
            region: region.to_owned(),
        })
    }

    /// # Errors
    /// [`Refusal::Resource`] for a text that could name a different host.
    pub fn foundry(resource: &str) -> Result<Self, Refusal> {
        let resource = resource.trim().to_ascii_lowercase();
        if !label(&resource) {
            return Err(Refusal::Resource);
        }
        Ok(Self::Foundry { resource })
    }

    /// The kind and the place, as they are stored: a base address, a region or a resource.
    #[must_use]
    pub fn stored(&self) -> (&'static str, &str) {
        match self {
            Self::OpenAiCompatible { base } => (OPENAI_COMPATIBLE, base.as_str()),
            Self::Anthropic => (ANTHROPIC, ""),
            Self::Bedrock { region } => (BEDROCK, region),
            Self::Foundry { resource } => (FOUNDRY, resource),
        }
    }

    /// Checks a stored place again, so a changed row cannot send the key to a different host.
    ///
    /// # Errors
    /// The refusal of the place, or [`Refusal::Kind`].
    pub fn from_stored(kind: &str, place: &str) -> Result<Self, Refusal> {
        match kind {
            OPENAI_COMPATIBLE => Self::openai_compatible(place),
            ANTHROPIC => Ok(Self::Anthropic),
            BEDROCK => Self::bedrock(place),
            FOUNDRY => Self::foundry(place),
            _ => Err(Refusal::Kind),
        }
    }

    /// The address for a request of `form`, or `None` when the upstream does not take it.
    #[must_use]
    pub fn endpoint(&self, form: Form, bedrock: BedrockPath) -> Option<Url> {
        let address = match (self, form) {
            (Self::OpenAiCompatible { base }, _) => return base.join(form.compatible_path()).ok(),
            (Self::Anthropic, Form::Messages) => "https://api.anthropic.com/v1/messages".to_owned(),
            (Self::Anthropic, _) => return None,
            (Self::Bedrock { region }, _) => {
                let host = format!("https://bedrock-mantle.{region}.api.aws");
                match form.openai_path() {
                    Some(path) => format!("{host}/{}/{path}", bedrock.as_str()),
                    None => format!("{host}/anthropic/v1/messages"),
                }
            }
            (Self::Foundry { resource }, _) => {
                let host = format!("https://{resource}.services.ai.azure.com");
                match form.openai_path() {
                    Some(path) => format!("{host}/openai/v1/{path}"),
                    None => format!("{host}/anthropic/v1/messages"),
                }
            }
        };
        Url::parse(&address).ok()
    }

    /// Where the provider lists its models. Foundry has none here: a request there names a
    /// deployment, which only the person knows.
    #[must_use]
    pub fn models(&self) -> Option<Url> {
        let address = match self {
            Self::OpenAiCompatible { base } => return base.join("models").ok(),
            Self::Anthropic => "https://api.anthropic.com/v1/models?limit=1000".to_owned(),
            Self::Bedrock { region } => {
                format!("https://bedrock-mantle.{region}.api.aws/v1/models")
            }
            Self::Foundry { .. } => return None,
        };
        Url::parse(&address).ok()
    }

    /// Where the provider says whether it knows the key, for one that gives its models to anyone.
    /// It is on the host that the key is for.
    #[must_use]
    pub fn key_check(&self) -> Option<Url> {
        match self {
            Self::OpenAiCompatible { base } if base.host_str() == Some(OPENROUTER) => {
                base.join("/api/v1/key").ok()
            }
            _ => None,
        }
    }

    /// The header that carries the key for the list of models.
    #[must_use]
    pub const fn models_key_header(&self) -> KeyHeader {
        match self {
            Self::Anthropic => KeyHeader::XApiKey,
            _ => KeyHeader::Bearer,
        }
    }

    #[must_use]
    pub const fn key_header(&self, form: Form) -> KeyHeader {
        match (self, form) {
            (Self::OpenAiCompatible { .. }, _) => KeyHeader::Bearer,
            (_, Form::Messages) => KeyHeader::XApiKey,
            _ => KeyHeader::Bearer,
        }
    }
}

/// One DNS label of lower-case letters, digits and inner hyphens. A dot, a slash or an `@`
/// would send the key to a different host.
fn label(text: &str) -> bool {
    (1..=MAX_LABEL).contains(&text.len())
        && !text.starts_with('-')
        && !text.ends_with('-')
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests;
