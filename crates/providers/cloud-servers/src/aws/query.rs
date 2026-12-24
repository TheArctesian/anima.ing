//! The EC2 Query API: a form in, XML out.

use serde::{Deserialize, de::DeserializeOwned};

use super::sign::{Key, Scope, authorization, sha256};
use crate::{Answer, Call, Caller, Credentials, Method, ProviderError};

const VERSION: &str = "2016-11-15";
const FORM: &str = "application/x-www-form-urlencoded; charset=utf-8";
/// Reads are asked at most this many times when the provider has a fault.
const READS: u8 = 3;
/// More pages than any account has.
const MOST_PAGES: u32 = 50;

/// The parameters of one action, encoded.
#[derive(Clone)]
pub struct Form(String);

impl Form {
    pub fn new(action: &str) -> Self {
        Self(format!("Action={action}&Version={VERSION}"))
    }

    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.0.push('&');
        encode(key, &mut self.0);
        self.0.push('=');
        encode(value, &mut self.0);
        self
    }

    /// `number` counts the filters from 1. A row passes a filter with any one of `values`.
    pub fn filter<'v>(
        self,
        number: usize,
        name: &str,
        values: impl IntoIterator<Item = &'v str>,
    ) -> Self {
        let form = self.with(&format!("Filter.{number}.Name"), name);
        (values.into_iter().enumerate()).fold(form, |form, (at, value)| {
            form.with(&format!("Filter.{number}.Value.{}", at + 1), value)
        })
    }

    /// The same for the same parameters only.
    pub fn digest(&self) -> String {
        sha256(self.0.as_bytes())
    }
}

fn encode(text: &str, into: &mut String) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            into.push(char::from(byte));
        } else {
            into.push('%');
            into.push(char::from(HEX[usize::from(byte >> 4)]));
            into.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
}

/// One page of a list.
pub trait Page: DeserializeOwned + Send {
    type Row: Send;

    /// The rows, and the token of the next page.
    fn split(self) -> (Vec<Self::Row>, Option<String>);
}

/// Where a signed POST goes.
pub struct Endpoint<'a> {
    pub host: String,
    pub region: &'a str,
    pub service: &'a str,
    pub content_type: &'static str,
    /// The action, for an API that takes it in a header.
    pub target: Option<&'a str>,
}

pub struct Ec2<'a> {
    pub credentials: Credentials,
    pub caller: &'a dyn Caller,
}

impl Ec2<'_> {
    pub fn region(&self) -> &str {
        self.credentials.get("region").unwrap_or_default()
    }

    /// For a read only: it is asked again after a fault.
    pub async fn read<T: DeserializeOwned>(&self, form: &Form) -> Result<T, ProviderError> {
        decoded(&self.ask(&self.endpoint(), form.0.as_bytes()).await?)
    }

    /// A read at `to`, asked again after a fault.
    pub async fn ask(&self, to: &Endpoint<'_>, body: &[u8]) -> Result<Answer, ProviderError> {
        let mut answer = self.post(to, body).await;
        for _ in 1..READS {
            if !matches!(answer, Err(ProviderError::Unavailable)) {
                break;
            }
            answer = self.post(to, body).await;
        }
        answer
    }

    /// Sent once.
    pub async fn change(&self, form: &Form) -> Result<Answer, ProviderError> {
        self.post(&self.endpoint(), form.0.as_bytes()).await
    }

    pub async fn all<P: Page>(&self, form: &Form) -> Result<Vec<P::Row>, ProviderError> {
        let mut rows = Vec::new();
        let mut asked = form.clone();
        for _ in 0..MOST_PAGES {
            let (more, next) = self.read::<P>(&asked).await?.split();
            rows.extend(more);
            let Some(next) = next.filter(|token| !token.is_empty()) else {
                break;
            };
            asked = form.clone().with("NextToken", &next);
        }
        Ok(rows)
    }

    fn endpoint(&self) -> Endpoint<'_> {
        let region = self.region();
        Endpoint {
            host: format!("ec2.{region}.amazonaws.com"),
            region,
            service: "ec2",
            content_type: FORM,
            target: None,
        }
    }

    /// Sent once, signed for `to`.
    async fn post(&self, to: &Endpoint<'_>, body: &[u8]) -> Result<Answer, ProviderError> {
        let scope = Scope {
            region: to.region,
            service: to.service,
            at: self.caller.now(),
        };
        let key = Key {
            id: self.credentials.get("access_key_id").unwrap_or_default(),
            secret: (self.credentials.get("secret_access_key")).unwrap_or_default(),
        };
        let stamp = scope.stamp();
        let mut signed = vec![
            ("content-type", to.content_type),
            ("host", to.host.as_str()),
            ("x-amz-date", stamp.as_str()),
        ];
        signed.extend(to.target.map(|target| ("x-amz-target", target)));
        let authorization = authorization(&key, &scope, &signed, body);
        let mut call = Call::new(Method::Post, format!("https://{}/", to.host))
            .header("authorization", authorization)
            .header("x-amz-date", stamp.clone())
            .body(to.content_type, body.to_vec());
        if let Some(target) = to.target {
            call = call.header("x-amz-target", target);
        }
        let answer = (self.caller.send(call).await).map_err(|_| ProviderError::Unavailable)?;
        if (200..300).contains(&answer.status) {
            Ok(answer)
        } else {
            Err(refusal(&answer))
        }
    }
}

pub fn decoded<T: DeserializeOwned>(answer: &Answer) -> Result<T, ProviderError> {
    let text = std::str::from_utf8(&answer.body).map_err(|_| ProviderError::Unexpected)?;
    quick_xml::de::from_str(text).map_err(|_| ProviderError::Unexpected)
}

#[derive(Default, Deserialize)]
struct Refusal {
    #[serde(rename = "Errors")]
    errors: Faults,
}

#[derive(Default, Deserialize)]
struct Faults {
    #[serde(rename = "Error")]
    first: Fault,
}

#[derive(Default, Deserialize)]
struct Fault {
    #[serde(rename = "Code")]
    code: String,
    #[serde(rename = "Message", default)]
    message: String,
}

/// The code decides and not the status: AWS answers 400, 403, 500 or 503 to more than one kind.
fn refusal(answer: &Answer) -> ProviderError {
    let Fault { code, message } = decoded::<Refusal>(answer).unwrap_or_default().errors.first;
    // A long code follows that only AWS can read.
    let words = (message
        .split("Encoded authorization failure message")
        .next())
    .unwrap_or_default();
    let status = match code.as_str() {
        "AuthFailure"
        | "InvalidClientTokenId"
        | "SignatureDoesNotMatch"
        | "IncompleteSignature"
        | "MissingAuthenticationToken"
        | "UnrecognizedClientException" => 401,
        "UnauthorizedOperation"
        | "AccessDenied"
        | "AccessDeniedException"
        | "OptInRequired"
        | "Blocked"
        | "PendingVerification" => 403,
        "InvalidInstanceID.NotFound" | "InvalidInstanceID.Malformed" => 404,
        "RequestLimitExceeded" | "Throttling" | "ThrottlingException" => 429,
        "IncorrectInstanceState" | "IncorrectState" => return ProviderError::Busy,
        "RequestExpired" => {
            let words = "The clock of the hub is wrong by more than 15 minutes.";
            return ProviderError::Refused(words.to_owned());
        }
        // A 5xx for which AWS made nothing for certain.
        "InsufficientInstanceCapacity" => 400,
        _ => answer.status,
    };
    ProviderError::of(status, Some(words))
}
