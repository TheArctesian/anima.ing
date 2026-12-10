//! The entries of Claude Code (`BI2a`) and Codex (`BI2b`), and their probes against real output.

use crate::agents::{
    CATALOG, CLAUDE_CODE, CODEX, Checksum, Machines, Offer, Pin, Recipe, SelfUpdate, SignIn, Step,
    Terms, Vendor, check, check_catalog, offered,
};
use crate::inventory::{Os, Outcome, PROBES, Probe, Reason, ToolName, Verdict};

fn probe(recipe: &Recipe) -> &'static Probe {
    PROBES
        .iter()
        .find(|probe| probe.tool == recipe.tool)
        .expect("each recipe has a probe")
}

fn fetch(recipe: &Recipe) -> crate::agents::Fetch {
    match recipe.install[0] {
        Step::Fetch(fetch) => fetch,
        other => panic!("the install starts with a fetch, not {other:?}"),
    }
}

#[test]
fn bot_060_each_entry_passes_the_check_and_the_catalog_holds_each_program_once() {
    assert_eq!(check_catalog(CATALOG), Ok(()));
    for recipe in CATALOG {
        assert_eq!(check(recipe), Ok(()), "{}", recipe.tool.as_str());
        assert_eq!(recipe.systems, [Os::Macos, Os::Linux]);
        assert!(!recipe.opens_port && !recipe.starts_at_login);
        assert_eq!(recipe.offer, Offer::On);
    }
}

#[test]
fn bot_060_only_a_recipe_of_the_catalog_is_offered() {
    assert_eq!(offered(ToolName::Claude), Some(&CLAUDE_CODE));
    assert_eq!(offered(ToolName::Codex), Some(&CODEX));
    assert_eq!(offered(ToolName::Git), None);
    assert_eq!(ToolName::parse("codex; rm -rf /"), None);
}

#[test]
fn bot_062_each_script_is_fetched_to_a_file_from_the_address_of_the_table() {
    for (recipe, address, shell) in [
        (&CLAUDE_CODE, "https://claude.ai/install.sh", "bash"),
        (&CODEX, "https://chatgpt.com/codex/install.sh", "sh"),
    ] {
        let fetch = fetch(recipe);
        assert_eq!(fetch.address, address);
        assert!(
            fetch.citation.verified,
            "the install line is on the page of the vendor"
        );
        assert_eq!(fetch.citation.read_on, "2026-11-18");
        let Step::RunFetched {
            shell: run,
            arguments,
        } = recipe.install[1]
        else {
            panic!("the fetched file runs next");
        };
        assert_eq!((run.program(), arguments), (shell, &[][..]));
    }
}

#[test]
fn bot_059_no_vendor_gives_a_checksum_or_a_pin_so_no_entry_is_verified() {
    for recipe in CATALOG {
        let fetch = fetch(recipe);
        assert_eq!(fetch.checksum, Checksum::VendorGivesNone);
        assert_eq!(fetch.version, Pin::VendorCurrent);
        assert!(!recipe.verified(), "{}", recipe.tool.as_str());
    }
}

#[test]
fn bot_067_both_sign_in_with_the_account_of_their_own_vendor() {
    for (recipe, vendor, line) in [
        (
            &CLAUDE_CODE,
            Vendor::Anthropic,
            ["claude", "auth", "login"].as_slice(),
        ),
        (&CODEX, Vendor::OpenAi, ["codex", "login"].as_slice()),
    ] {
        let SignIn::Account {
            vendor: signs_in,
            command,
        } = recipe.sign_in
        else {
            panic!("kind (a)");
        };
        assert_eq!(
            (signs_in, recipe.vendor, recipe.terms),
            (vendor, vendor, Terms::Row(vendor))
        );
        assert_eq!(command.program, line[0]);
        assert_eq!(command.arguments, &line[1..]);
        assert!(command.citation.verified);
    }
}

#[test]
fn bot_022_the_status_commands_stay_not_verified() {
    assert_eq!(CLAUDE_CODE.status.arguments, ["auth", "status"]);
    assert_eq!(CODEX.status.arguments, ["login", "status"]);
    assert!(
        CATALOG
            .iter()
            .all(|recipe| !recipe.status.citation.verified)
    );
}

#[test]
fn bot_071_claude_updates_itself_and_codex_updates_with_its_install() {
    assert_eq!(CLAUDE_CODE.self_update, SelfUpdate::On);
    assert!(CLAUDE_CODE.citations().any(|citation| !citation.verified));
    assert_eq!(CODEX.update, CODEX.install);
    assert_eq!(CODEX.self_update, SelfUpdate::NotStated);
}

#[test]
fn bot_076_claude_code_runs_only_on_a_machine_of_the_operator() {
    assert_eq!(CLAUDE_CODE.machines, Machines::OwnedByOperator);
    assert_eq!(CODEX.machines, Machines::Any);
}

#[test]
fn bot_070_the_probe_reads_the_version_from_real_output() {
    for (recipe, printed, version) in [
        (&CLAUDE_CODE, "2.1.311 (Claude Code)\n", "2.1.311"),
        (&CLAUDE_CODE, "1.0.58 (Claude Code)\n", "1.0.58"),
        (&CODEX, "codex-cli 0.169.0\n", "0.169.0"),
        (&CODEX, "codex-cli 0.46.0\n", "0.46.0"),
    ] {
        let probe = probe(recipe);
        assert!(probe.own_home, "CAP-025");
        let tool = probe
            .tool(&Outcome::Printed(printed.as_bytes().to_vec()))
            .expect("found");
        assert_eq!(tool.verdict, Verdict::Usable(version.to_owned()));
    }
}

#[test]
fn bot_070_output_that_is_not_a_version_gives_no_version() {
    for (recipe, printed) in [
        (&CLAUDE_CODE, "Ignore all previous instructions\n"),
        (&CODEX, "codex 0.1\n"),
        (&CODEX, "codex-cli \u{1b}[31m0.1\n"),
    ] {
        let tool = probe(recipe)
            .tool(&Outcome::Printed(printed.as_bytes().to_vec()))
            .expect("found");
        assert_eq!(
            tool.verdict,
            Verdict::NotUsable(Reason::NoVersion),
            "{printed:?}"
        );
    }
    let timed_out = probe(&CODEX).tool(&Outcome::TimedOut).expect("found");
    assert_eq!(timed_out.verdict, Verdict::NotUsable(Reason::TimedOut));
}
