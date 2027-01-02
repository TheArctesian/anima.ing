use super::{BedrockPath, Form, KeyHeader, Refusal, Upstream};

fn address(upstream: &Upstream, form: Form) -> Option<String> {
    upstream.endpoint(form, BedrockPath::V1).map(String::from)
}

#[test]
fn a_compatible_base_keeps_its_path_with_or_without_the_last_slash() {
    for base in [
        "https://api.deepinfra.com/v1/openai",
        "https://api.deepinfra.com/v1/openai/",
    ] {
        let upstream = Upstream::openai_compatible(base).unwrap();
        assert_eq!(
            address(&upstream, Form::ChatCompletions).as_deref(),
            Some("https://api.deepinfra.com/v1/openai/chat/completions")
        );
        assert_eq!(
            upstream.models().map(String::from).as_deref(),
            Some("https://api.deepinfra.com/v1/openai/models")
        );
    }
}

#[test]
fn a_compatible_provider_takes_messages_below_the_same_base() {
    let upstream = Upstream::openai_compatible("https://api.example.com/v1").unwrap();
    assert_eq!(
        address(&upstream, Form::Messages).as_deref(),
        Some("https://api.example.com/v1/messages")
    );
    assert_eq!(upstream.key_header(Form::Messages), KeyHeader::Bearer);
}

#[test]
fn a_compatible_base_that_is_not_plain_https_is_refused() {
    for base in [
        "http://api.example.com/v1",
        "https://key@api.example.com/v1",
        "https://api.example.com/v1?key=x",
        "https://api.example.com/v1#x",
        "api.example.com/v1",
        "",
    ] {
        assert_eq!(
            Upstream::openai_compatible(base),
            Err(Refusal::Base),
            "{base}"
        );
    }
}

#[test]
fn each_base_that_is_taken_can_be_read_again() {
    let filled = |length: usize, with: &str| {
        let host = "https://api.example.com/";
        format!("{host}{}", with.repeat((length - host.len()) / with.len()))
    };
    for base in [filled(299, "a"), filled(300, "a"), filled(120, "\u{e9}")] {
        if let Ok(upstream) = Upstream::openai_compatible(&base) {
            let (kind, place) = upstream.stored();
            assert_eq!(Upstream::from_stored(kind, place), Ok(upstream.clone()));
        }
    }
    assert!(Upstream::openai_compatible(&filled(299, "a")).is_ok());
    for base in [filled(300, "a"), filled(300, "\u{e9}")] {
        assert_eq!(Upstream::openai_compatible(&base), Err(Refusal::Base));
    }
}

#[test]
fn a_region_or_a_resource_cannot_name_a_different_host() {
    for text in [
        "us-east-1.evil.example/",
        "us-east-1@evil.example",
        "us-east-1#",
        "-us-east-1",
        "",
    ] {
        assert_eq!(Upstream::bedrock(text), Err(Refusal::Region), "{text}");
        assert_eq!(Upstream::foundry(text), Err(Refusal::Resource), "{text}");
    }
    assert_eq!(Upstream::bedrock("evil"), Err(Refusal::Region));
}

#[test]
fn each_cloud_keeps_the_key_on_its_own_host() {
    let bedrock = Upstream::bedrock("us-east-1").unwrap();
    let foundry = Upstream::foundry("My-Team").unwrap();
    for form in [Form::ChatCompletions, Form::Responses, Form::Messages] {
        let host = |upstream: &Upstream| {
            upstream
                .endpoint(form, BedrockPath::OpenAiV1)
                .and_then(|url| url.host_str().map(str::to_owned))
        };
        assert_eq!(
            host(&bedrock).as_deref(),
            Some("bedrock-mantle.us-east-1.api.aws")
        );
        assert_eq!(
            host(&foundry).as_deref(),
            Some("my-team.services.ai.azure.com")
        );
    }
}

#[test]
fn anthropic_takes_only_messages_with_its_own_key_header() {
    assert_eq!(address(&Upstream::Anthropic, Form::ChatCompletions), None);
    assert_eq!(address(&Upstream::Anthropic, Form::Responses), None);
    assert_eq!(
        Upstream::Anthropic.key_header(Form::Messages),
        KeyHeader::XApiKey
    );
}

#[test]
fn bedrock_serves_a_model_under_the_path_of_that_model() {
    let bedrock = Upstream::bedrock("eu-west-1").unwrap();
    let at = |form, path| bedrock.endpoint(form, path).map(String::from);
    let host = "https://bedrock-mantle.eu-west-1.api.aws";
    assert_eq!(
        at(Form::Responses, BedrockPath::V1),
        Some(format!("{host}/v1/responses"))
    );
    assert_eq!(
        at(Form::Responses, BedrockPath::OpenAiV1),
        Some(format!("{host}/openai/v1/responses"))
    );
    assert_eq!(
        at(Form::Messages, BedrockPath::OpenAiV1),
        Some(format!("{host}/anthropic/v1/messages"))
    );
    assert_eq!(bedrock.key_header(Form::Messages), KeyHeader::XApiKey);
    assert_eq!(bedrock.key_header(Form::Responses), KeyHeader::Bearer);
}

#[test]
fn a_stored_upstream_is_checked_again_when_it_is_read() {
    for upstream in [
        Upstream::openai_compatible("https://api.deepinfra.com/v1/openai").unwrap(),
        Upstream::Anthropic,
        Upstream::bedrock("us-west-2").unwrap(),
        Upstream::foundry("my-team").unwrap(),
    ] {
        let (kind, place) = upstream.stored();
        assert_eq!(Upstream::from_stored(kind, place), Ok(upstream.clone()));
    }
    assert_eq!(
        Upstream::from_stored("bedrock", "us-east-1.evil.example"),
        Err(Refusal::Region)
    );
    assert_eq!(Upstream::from_stored("other", ""), Err(Refusal::Kind));
}
