use proptest::prelude::*;

use super::{PAGE, leak, sound, with_step};
use crate::agents::{
    Checksum, Command, Fetch, Pin, Place, Recipe, Refusal, SelfUpdate, Shell, SignIn, Step, Terms,
    Vendor, check, check_catalog,
};
use crate::inventory::{Os, ToolName};

#[test]
fn bot_061_a_sound_recipe_passes() {
    assert_eq!(check(&sound()), Ok(()));
    assert_eq!(
        check(&with_step("npm", &["install", "-g", "@vendor/cli@1.2.3"])),
        Ok(())
    );
}

#[test]
fn bot_063_a_step_that_needs_root_is_refused_and_named() {
    for (program, arguments) in [
        ("sudo", &["npm", "install"][..]),
        ("doas", &[]),
        ("apt-get", &["install", "agent"]),
        ("dnf", &["install", "agent"]),
        ("npm", &["sudo"]),
    ] {
        assert_eq!(
            check(&with_step(program, arguments)),
            Err(Refusal::Root(Place::Install(2))),
            "{program}"
        );
    }
    assert_eq!(
        Refusal::Root(Place::Install(2)).to_string(),
        "install step 3 needs root (BOT-063)"
    );
}

#[test]
fn bot_061_a_step_that_takes_free_text_is_refused() {
    for argument in [
        "$PROMPT",
        "{folder}",
        "a;b",
        "a|b",
        "`id`",
        "two words",
        "line\nbreak",
        "",
        "it's",
        "%s",
    ] {
        assert_eq!(
            check(&with_step("npm", &[argument])),
            Err(Refusal::FreeText(Place::Install(2))),
            "{argument:?}"
        );
    }
    for program in [
        "sh",
        "bash",
        "env",
        "xargs",
        "python3",
        "/usr/bin/npm",
        "Npm",
        "npm run",
    ] {
        assert_eq!(
            check(&with_step(program, &["-c", "echo"])),
            Err(Refusal::FreeText(Place::Install(2))),
            "{program}"
        );
    }
}

#[test]
fn bot_062_a_download_is_only_a_checked_fetch_of_a_plain_https_address() {
    assert_eq!(
        check(&with_step(
            "curl",
            &["-fsSL", "https://vendor.example/install.sh"]
        )),
        Err(Refusal::Download(Place::Install(2)))
    );
    let run_alone = Recipe {
        install: &[Step::RunFetched {
            shell: Shell::Sh,
            arguments: &[],
        }],
        ..sound()
    };
    assert_eq!(
        check(&run_alone),
        Err(Refusal::Unfetched(Place::Install(0)))
    );
    for address in [
        "http://vendor.example/install.sh",
        "https://user@vendor.example/install.sh",
        "https:///install.sh",
        "https://vendor.example/install sh",
    ] {
        let fetch = Fetch {
            address: leak(address.to_owned()).as_str(),
            checksum: Checksum::VendorGivesNone,
            version: Pin::VendorCurrent,
            citation: PAGE,
        };
        let recipe = Recipe {
            install: leak([Step::Fetch(fetch)]).as_slice(),
            ..sound()
        };
        assert_eq!(
            check(&recipe),
            Err(Refusal::Address(Place::Install(0))),
            "{address}"
        );
    }
}

#[test]
fn bot_059_a_pinned_version_must_be_a_version() {
    let fetch = Fetch {
        address: "https://vendor.example/install.sh",
        checksum: Checksum::Sha256([7; 32]),
        version: Pin::Exact("1.0; rm"),
        citation: PAGE,
    };
    let recipe = Recipe {
        update: leak([Step::Fetch(fetch)]).as_slice(),
        ..sound()
    };
    assert_eq!(check(&recipe), Err(Refusal::Version(Place::Update(0))));
}

#[test]
fn bot_064_a_recipe_opens_no_port_and_starts_no_service() {
    let port = Recipe {
        opens_port: true,
        ..sound()
    };
    assert_eq!(check(&port), Err(Refusal::Port(Place::Recipe)));
    let login = Recipe {
        starts_at_login: true,
        ..sound()
    };
    assert_eq!(check(&login), Err(Refusal::Service(Place::Recipe)));
    assert_eq!(
        check(&with_step("agent", &["--port=8080"])),
        Err(Refusal::Port(Place::Install(2)))
    );
    for program in ["systemctl", "launchctl", "crontab"] {
        assert_eq!(
            check(&with_step(program, &["enable"])),
            Err(Refusal::Service(Place::Install(2)))
        );
    }
}

#[test]
fn bot_066_no_step_touches_a_login_a_token_or_a_key() {
    for (program, arguments) in [
        ("claude", &["setup-token"][..]),
        ("codex", &["login", "--with-api-key"]),
        ("cat", &["/home/me/.codex/auth.json"]),
        ("cp", &["-r", "/home/me/.claude", "/srv"]),
        ("security", &["find-generic-password"]),
    ] {
        assert_eq!(
            check(&with_step(program, arguments)),
            Err(Refusal::Login(Place::Install(2))),
            "{program} {arguments:?}"
        );
    }
}

#[test]
fn bot_078_a_recipe_offers_only_the_login_of_its_own_vendor() {
    let SignIn::Account { command, .. } = sound().sign_in else {
        panic!("Codex signs in with an account");
    };
    let foreign = Recipe {
        sign_in: SignIn::Account {
            vendor: Vendor::Anthropic,
            command,
        },
        ..sound()
    };
    assert_eq!(check(&foreign), Err(Refusal::ForeignLogin(Place::SignIn)));
    let terms = Recipe {
        terms: Terms::Row(Vendor::Anthropic),
        ..sound()
    };
    assert_eq!(check(&terms), Err(Refusal::Terms));
    let key = Recipe {
        sign_in: SignIn::Key { how: " " },
        ..sound()
    };
    assert_eq!(check(&key), Err(Refusal::FreeText(Place::SignIn)));
}

#[test]
fn bot_070_a_recipe_needs_a_probe_with_a_home_of_its_own_and_a_supported_system() {
    let no_home = Recipe {
        tool: ToolName::Git,
        ..sound()
    };
    assert_eq!(check(&no_home), Err(Refusal::Probe));
    for systems in [&[][..], &[Os::Linux, Os::Windows]] {
        let recipe = Recipe { systems, ..sound() };
        assert_eq!(check(&recipe), Err(Refusal::Systems));
    }
}

#[test]
fn bot_071_a_self_update_switch_is_a_fixed_environment() {
    for environment in [&[][..], &[("lower", "1")], &[("DISABLE", "$(id)")]] {
        let recipe = Recipe {
            self_update: SelfUpdate::SwitchedOff(environment),
            ..sound()
        };
        assert_eq!(check(&recipe), Err(Refusal::FreeText(Place::Recipe)));
    }
    let switched = Recipe {
        self_update: SelfUpdate::SwitchedOff(&[("DISABLE_UPDATES", "1")]),
        ..sound()
    };
    assert_eq!(check(&switched), Ok(()));
}

#[test]
fn each_command_has_a_page_and_a_date() {
    let status = Command {
        program: "codex",
        arguments: &["login", "status"],
        citation: crate::agents::Citation {
            read_on: "18 November",
            ..PAGE
        },
    };
    let recipe = Recipe { status, ..sound() };
    assert_eq!(check(&recipe), Err(Refusal::Citation(Place::Status)));
}

#[test]
fn bot_060_the_catalog_holds_one_recipe_for_each_program() {
    assert_eq!(check_catalog(&[sound()]), Ok(()));
    assert_eq!(
        check_catalog(&[sound(), sound()]),
        Err(Refusal::Twice(ToolName::Codex))
    );
}

proptest! {
    /// Any argument with a character that a shell or a template reads is refused, and no
    /// argument makes the check panic (BOT-061).
    #[test]
    fn bot_061_no_argument_with_shell_text_passes(
        head in "[a-z]{0,8}",
        meta in prop::sample::select(&['$', '`', ';', '|', '&', '<', '>', '(', '{', '*', ' ', '\n', '"'][..]),
        tail in "\\PC{0,16}",
    ) {
        let argument = format!("{head}{meta}{tail}");
        prop_assert!(check(&with_step("npm", &[&argument])).is_err());
    }

    #[test]
    fn bot_061_the_check_never_panics(program in "\\PC{0,24}", argument in "\\PC{0,64}") {
        let _ = check(&with_step(&program, &[&argument]));
    }
}
