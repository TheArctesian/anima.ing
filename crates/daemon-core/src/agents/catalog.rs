//! The one catalog of agent recipes (BOT-040, BOT-060, BOT-077), compiled into the daemon. Each
//! value comes from the table of recipes of bots.md, "Install an agent on a machine", as read on
//! 2026-11-18. A command that the table marks "not verified" has `verified: false`, and no
//! vendor of the table gives a checksum or a version pin, so no entry is [`Recipe::verified`]:
//! `BI11` checks them on real machines (BOT-059, BOT-062).

use super::recipe::{
    Checksum, Citation, Command, Fetch, Machines, Offer, Pin, Recipe, SelfUpdate, Shell, SignIn,
    Step, Terms, Vendor,
};
use crate::inventory::{Os, ToolName};

const READ_ON: &str = "2026-11-18";
const SYSTEMS: &[Os] = &[Os::Macos, Os::Linux];

const fn cited(page: &'static str, verified: bool) -> Citation {
    Citation {
        page,
        read_on: READ_ON,
        verified,
    }
}

const CLAUDE_SETUP: &str = "https://docs.claude.com/en/docs/claude-code/setup";
const CLAUDE_AUTH: &str = "https://code.claude.com/docs/en/authentication";

/// `curl -fsSL https://claude.ai/install.sh | bash`, as a fetch to a file and a run (BOT-062).
const CLAUDE_INSTALL: &[Step] = &[
    Step::Fetch(Fetch {
        address: "https://claude.ai/install.sh",
        checksum: Checksum::VendorGivesNone,
        version: Pin::VendorCurrent,
        citation: cited(CLAUDE_SETUP, true),
    }),
    Step::RunFetched {
        shell: Shell::Bash,
        arguments: &[],
    },
];

/// Claude Code (`BI2a`): the unmodified `claude` with the operator's own login, on a machine that
/// the operator owns (BOT-032, BOT-076). `claude setup-token` is never a step (BOT-066).
pub const CLAUDE_CODE: Recipe = Recipe {
    tool: ToolName::Claude,
    vendor: Vendor::Anthropic,
    terms: Terms::Row(Vendor::Anthropic),
    systems: SYSTEMS,
    install: CLAUDE_INSTALL,
    // Not verified: `claude update`.
    update: &[Step::Run(Command {
        program: "claude",
        arguments: &["update"],
        citation: cited(CLAUDE_SETUP, false),
    })],
    // The native install updates itself (setup page); no switch against it is verified (BOT-071).
    self_update: SelfUpdate::On,
    // Not verified: `claude auth status` (BOT-022).
    status: Command {
        program: "claude",
        arguments: &["auth", "status"],
        citation: cited(CLAUDE_AUTH, false),
    },
    sign_in: SignIn::Account {
        vendor: Vendor::Anthropic,
        command: Command {
            program: "claude",
            arguments: &["auth", "login"],
            citation: cited(CLAUDE_AUTH, true),
        },
    },
    opens_port: false,
    starts_at_login: false,
    machines: Machines::OwnedByOperator,
    offer: Offer::On,
};

const CODEX_CLI: &str = "https://developers.openai.com/codex/cli";
const CODEX_AUTH: &str = "https://developers.openai.com/codex/auth";

/// `curl -fsSL https://chatgpt.com/codex/install.sh | sh`, as a fetch to a file and a run; the
/// same command updates it (Codex CLI page).
const CODEX_INSTALL: &[Step] = &[
    Step::Fetch(Fetch {
        address: "https://chatgpt.com/codex/install.sh",
        checksum: Checksum::VendorGivesNone,
        version: Pin::VendorCurrent,
        citation: cited(CODEX_CLI, true),
    }),
    Step::RunFetched {
        shell: Shell::Sh,
        arguments: &[],
    },
];

/// Codex (`BI2b`): `codex login` in the browser of the machine; `codex login --with-api-key` is
/// never a step (BOT-066). The terms row is BOT-033.
pub const CODEX: Recipe = Recipe {
    tool: ToolName::Codex,
    vendor: Vendor::OpenAi,
    terms: Terms::Row(Vendor::OpenAi),
    systems: SYSTEMS,
    install: CODEX_INSTALL,
    update: CODEX_INSTALL,
    self_update: SelfUpdate::NotStated,
    // Not verified: `codex login status` (BOT-022).
    status: Command {
        program: "codex",
        arguments: &["login", "status"],
        citation: cited(CODEX_AUTH, false),
    },
    sign_in: SignIn::Account {
        vendor: Vendor::OpenAi,
        command: Command {
            program: "codex",
            arguments: &["login"],
            citation: cited(CODEX_AUTH, true),
        },
    },
    opens_port: false,
    starts_at_login: false,
    machines: Machines::Any,
    offer: Offer::On,
};

/// The catalog. The recipes of Gemini CLI, Cursor CLI, Pi and `OpenCode` are `BI2c` to `BI2f`.
pub const CATALOG: &[Recipe] = &[CLAUDE_CODE, CODEX];

/// The recipe of `tool` that a release offers (BOT-074): only a recipe of the catalog runs, and
/// the hub names only the program (BOT-060, BOT-061).
#[must_use]
pub fn offered(tool: ToolName) -> Option<&'static Recipe> {
    CATALOG
        .iter()
        .find(|recipe| recipe.tool == tool && recipe.offer == Offer::On)
}
