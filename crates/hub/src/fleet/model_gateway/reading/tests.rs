use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::{Fault, check, models};
use crate::fleet::{
    cloud_servers::providers::{Answer, Call, Caller, Unreachable},
    credentials::Secret,
    model_gateway::upstream::Upstream,
};

/// The address and the headers of a request.
type Came = (String, Vec<(&'static str, String)>);

/// Answers each call with one reply and keeps the address and the headers that came.
struct Provider {
    reply: Result<(u16, &'static str), Unreachable>,
    came: Mutex<Vec<Came>>,
}

#[async_trait]
impl Caller for Provider {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
        assert!(!call.own_address, "only a public address may be reached");
        let headers = (call.headers.iter())
            .map(|(name, value)| (*name, value.to_string()))
            .collect();
        self.came.lock().unwrap().push((call.url, headers));
        self.reply.map(|(status, body)| Answer {
            status,
            body: body.as_bytes().to_vec(),
        })
    }

    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

fn provider(reply: Result<(u16, &'static str), Unreachable>) -> Provider {
    Provider {
        reply,
        came: Mutex::default(),
    }
}

fn key() -> Secret {
    Secret::new(b"a-test-key".to_vec())
}

fn compatible() -> Upstream {
    Upstream::openai_compatible("https://api.example.com/v1").unwrap()
}

#[tokio::test]
async fn the_list_is_in_order_and_has_no_name_that_a_request_cannot_carry() {
    let body = r#"{"object":"list","data":[{"id":"org/b","owned_by":"x"},{"id":"a"},{"id":"a"},{"id":"two words"},{"id":""}]}"#;
    let caller = provider(Ok((200, body)));
    let listed = models(&caller, &compatible(), &key()).await.unwrap();
    assert_eq!(listed, ["a", "org/b"]);
    let came = caller.came.into_inner().unwrap();
    let bearer = ("authorization", "Bearer a-test-key".to_owned());
    assert_eq!(
        came,
        [("https://api.example.com/v1/models".to_owned(), vec![bearer])]
    );
}

#[tokio::test]
async fn anthropic_gets_its_own_header_and_never_a_bearer() {
    let caller = provider(Ok((200, r#"{"data":[]}"#)));
    models(&caller, &Upstream::Anthropic, &key()).await.unwrap();
    let (address, headers) = caller.came.into_inner().unwrap().remove(0);
    assert!(address.starts_with("https://api.anthropic.com/"));
    assert_eq!(headers[0], ("x-api-key", "a-test-key".to_owned()));
    assert!(headers.iter().all(|(name, _)| *name != "authorization"));
}

#[tokio::test]
async fn each_answer_has_one_fault_and_no_words_of_the_provider() {
    for (reply, fault) in [
        (Ok((401, "secret words")), Fault::Key),
        (Ok((403, r#"{"error":"secret words"}"#)), Fault::Key),
        (Ok((403, "<html>secret words")), Fault::Unavailable),
        (Ok((404, "secret words")), Fault::NoList),
        (Ok((200, "<html>secret words")), Fault::NoList),
        (Ok((302, "secret words")), Fault::Unavailable),
        (Ok((500, "secret words")), Fault::Unavailable),
        (Err(Unreachable), Fault::Unreachable),
    ] {
        let found = models(&provider(reply), &compatible(), &key()).await;
        assert_eq!(found, Err(fault));
        assert!(!fault.to_string().contains("secret"));
    }
}

#[tokio::test]
async fn foundry_is_not_asked_for_a_list() {
    let caller = provider(Ok((200, r#"{"data":[]}"#)));
    let foundry = Upstream::foundry("my-team").unwrap();
    assert_eq!(models(&caller, &foundry, &key()).await, Err(Fault::NoList));
    assert_eq!(caller.came.into_inner().unwrap(), Vec::<Came>::new());
}

#[tokio::test]
async fn openrouter_lists_its_models_to_anyone_so_it_is_asked_about_the_key() {
    struct OpenRouter(u16);

    #[async_trait]
    impl Caller for OpenRouter {
        async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
            let signed = ("authorization", "Bearer a-test-key");
            assert!((call.headers.iter()).any(|(name, value)| (*name, value.as_str()) == signed));
            let (status, body) = match call.url.as_str() {
                "https://openrouter.ai/api/v1/key" => (self.0, "{}"),
                "https://openrouter.ai/api/v1/models" => (200, r#"{"data":[{"id":"a/b"}]}"#),
                other => panic!("{other}"),
            };
            let body = body.as_bytes().to_vec();
            Ok(Answer { status, body })
        }

        fn now(&self) -> DateTime<Utc> {
            Utc::now()
        }
    }
    let upstream = Upstream::openai_compatible("https://openrouter.ai/api/v1").unwrap();
    for (status, found) in [
        (200, Ok(())),
        (401, Err(Fault::Key)),
        (404, Ok(())),
        (500, Err(Fault::Unavailable)),
    ] {
        let checked = check(&OpenRouter(status), &upstream, &key()).await;
        assert_eq!(checked, found, "{status}");
    }
    let elsewhere = Upstream::openai_compatible("https://openrouter.ai.example.com/api/v1");
    assert_eq!(elsewhere.unwrap().key_check(), None);
}
