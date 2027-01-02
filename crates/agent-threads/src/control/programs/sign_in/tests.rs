use super::*;

const PAGE: &str = "https://github.com/login/oauth/authorize?client_id=Ov23ctDVkRmgkPke0Mmm&redirect_uri=http%3A%2F%2F127.0.0.1%3A50123%2Fcallback&scope=read%3Auser+repo&state=made&code_challenge=made&code_challenge_method=S256";

fn printed(page: &str) -> String {
    format!(
        "Opening your browser to authenticate...\n\nIf it doesn't open automatically, visit:\n{page}\n\nWaiting for authorization...\n"
    )
}

#[test]
fn th263_the_page_of_copilot_is_read_only_when_its_line_is_complete() {
    let output = printed(PAGE);
    assert_eq!(copilot_page(output.as_bytes()).unwrap().shown(), PAGE);
    let cut = output.find("S256").unwrap() + 4;
    assert_eq!(copilot_page(&output.as_bytes()[..cut]), None);
}

#[test]
fn th263_a_page_that_is_not_the_one_of_the_vendor_never_goes_to_a_browser() {
    for (from, to) in [
        ("https://github.com/", "http://github.com/"),
        ("https://github.com/", "https://github.com.example/"),
        ("https://github.com/", "https://example@github.com/"),
        ("https://github.com/", "https://github.com:444/"),
        ("Ov23ctDVkRmgkPke0Mmm", "Ov23other"),
        ("127.0.0.1%3A50123", "example.com%3A50123"),
        ("127.0.0.1%3A50123", "127.0.0.1%3A50123%40example.com"),
        ("state=made", "state="),
        ("S256", "plain"),
        ("&scope", "&client_id=other&scope"),
    ] {
        let page = PAGE.replace(from, to);
        assert_ne!(page, PAGE);
        assert!(
            !page_ok((Program::Copilot, SignInWith::GithubCopilot), &page),
            "{page}"
        );
    }
}

#[test]
fn th263_opencode_gives_the_device_page_of_github_with_a_code_and_its_own_page_with_none() {
    let github = SignInWith::GithubCopilot;
    let device = "https://github.com/login/device";
    let (page, code) = device_page(github, device, "Enter code: WDJB-MJHT").unwrap();
    assert_eq!(page.shown(), device);
    assert_eq!(code.unwrap().shown(), "WDJB-MJHT");
    for (page, words) in [
        (
            "https://github.com/login/device?x=1",
            "Enter code: WDJB-MJHT",
        ),
        ("https://example.com/login/device", "Enter code: WDJB-MJHT"),
        (device, "Enter code: <b>WDJB</b>"),
        (device, "WDJB-MJHT"),
    ] {
        assert_eq!(device_page(github, page, words), None, "{page} {words}");
    }

    let own = SignInWith::OpencodeAccount;
    let page = "https://opencode.ai/console/device?code=WDJB-MJHT";
    assert_eq!(device_page(own, page, "").unwrap().1, None);
    for page in [
        "https://opencode.ai.example/device",
        "https://notopencode.ai/device",
        "https://other.opencode.ai/device",
        "http://opencode.ai/device",
        "https://opencode.ai/de vice",
    ] {
        assert_eq!(device_page(own, page, ""), None, "{page}");
    }
}

#[test]
fn th263_the_page_and_the_code_are_in_no_debug_text() {
    let row = SignInRow {
        program: Program::Opencode,
        with: SignInWith::GithubCopilot,
        phase: SignInPhase::Waiting {
            page: PAGE.to_owned().into(),
            code: Some("WDJB-MJHT".to_owned().into()),
        },
    };
    let text = format!("{row:?}");
    assert!(
        !text.contains("github.com") && !text.contains("WDJB"),
        "{text}"
    );
    let wire = serde_json::to_value(&row).unwrap();
    assert_eq!(wire["phase"], "waiting");
    assert_eq!(wire["code"], "WDJB-MJHT");
    assert_eq!(serde_json::from_value::<SignInRow>(wire).unwrap(), row);
}

#[test]
fn th263_a_key_goes_in_a_call_and_never_in_the_words_of_an_error() {
    let call =
        r#"{"call":"sign_in","program":"opencode","with":"anthropic_key","key":"made-key-0001"}"#;
    let action: crate::control::Action = serde_json::from_str(call).unwrap();
    assert!(!format!("{action:?}").contains("made-key"), "{action:?}");
    assert_eq!(serde_json::to_string(&action).unwrap(), call);
    for with in SignInWith::ALL {
        assert!(!with.needs_key() || !with.fits(Program::Copilot));
        assert!(!with.needs_key() || !page_ok((Program::Opencode, with), "https://opencode.ai/"));
    }
    assert!(key_ok("made-key-0001"));
    for bad in ["short", "made key 0001", "made-key\n0001", &"k".repeat(513)] {
        assert!(!key_ok(bad), "{bad}");
    }
}
