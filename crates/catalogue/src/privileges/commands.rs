//! The commands of a service (SF-251): a shell in one can run any text, so it needs a person who read it.

use compose_rules::Node;

const SHELLS: [&str; 7] = ["sh", "bash", "ash", "dash", "zsh", "busybox", "env"];
/// Interpreters that run code given in a word, with the short and long options that take it (SF-252).
const INLINE: [(&str, &str, &[&str]); 9] = [
    ("perl", "eE", &[]),
    ("node", "ep", &["--eval", "--print"]),
    ("nodejs", "ep", &["--eval", "--print"]),
    ("bun", "ep", &["--eval", "--print"]),
    ("python", "c", &[]),
    ("pypy", "c", &[]),
    ("ruby", "e", &[]),
    ("php", "r", &[]),
    ("lua", "e", &[]),
];
/// The interpreters whose subcommand `eval` runs code given in a word.
const EVAL: [&str; 1] = ["deno"];
/// An awk program that calls `system`, reads with `getline` or uses a pipe `|` runs a command.
const AWK: [&str; 4] = ["awk", "gawk", "mawk", "nawk"];
const AWK_COMMAND: [&str; 3] = ["system", "getline", "|"];
/// The variables of the init of `LinuxServer` that get or install code at the start.
const MODS: [&str; 3] = ["DOCKER_MODS", "INSTALL_PACKAGES", "INSTALL_PIP_PACKAGES"];
/// The server program of PostgreSQL, whose option `-c name=value` sets one setting and runs no
/// shell (HOST-073, task H325).
const DATABASE: &str = "postgres";
/// The settings of PostgreSQL that `-c` may set without a reviewed command. Each takes a number,
/// a size, a time or a switch. None of them runs a program, loads a library or names a file:
/// `archive_command`, `restore_command`, `ssl_passphrase_command`, `shared_preload_libraries`,
/// `config_file` and the like are not here, so they still need a person who read them.
const DATABASE_SETTINGS: [&str; 22] = [
    "checkpoint_completion_target",
    "checkpoint_timeout",
    "default_statistics_target",
    "effective_cache_size",
    "effective_io_concurrency",
    "huge_pages",
    "idle_in_transaction_session_timeout",
    "jit",
    "lock_timeout",
    "maintenance_work_mem",
    "max_connections",
    "max_locks_per_transaction",
    "max_parallel_workers",
    "max_parallel_workers_per_gather",
    "max_wal_size",
    "max_worker_processes",
    "min_wal_size",
    "random_page_cost",
    "shared_buffers",
    "statement_timeout",
    "wal_buffers",
    "work_mem",
];

fn split(node: Option<&Node>) -> Vec<&str> {
    match node {
        Some(Node::Text(text)) => text.split_whitespace().collect(),
        Some(Node::List(items)) => items
            .iter()
            .filter_map(Node::text)
            .flat_map(str::split_whitespace)
            .collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn entrypoint(service: &Node) -> Vec<&str> {
    split(service.get("entrypoint"))
}

/// The words of the health check's test, and whether a shell runs them (one text, or `CMD-SHELL`).
fn health(service: &Node) -> (Vec<&str>, bool) {
    let test = service
        .get("healthcheck")
        .and_then(|check| check.get("test"));
    match test {
        Some(Node::Text(_)) => (split(test), true),
        Some(Node::List(items)) => {
            let words = items
                .iter()
                .skip(1)
                .filter_map(Node::text)
                .flat_map(str::split_whitespace)
                .collect();
            let shell = items.first().and_then(Node::text) == Some("CMD-SHELL");
            (words, shell)
        }
        _ => (Vec::new(), false),
    }
}

pub(crate) fn words(service: &Node) -> Vec<&str> {
    let mut found = entrypoint(service);
    found.extend(split(service.get("command")));
    found.extend(health(service).0);
    found
}

fn is_shell(word: &str) -> bool {
    let program = word.rsplit('/').next().unwrap_or(word);
    SHELLS.contains(&program) || word == "-c"
}

/// `name=value` with a name of [`DATABASE_SETTINGS`] and a value of letters, digits and `.`
/// only: no space, quote, `$`, `;`, `/` or other character that a shell or a path would need.
fn is_database_setting(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, value)| {
        DATABASE_SETTINGS.contains(&name)
            && !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.')
    })
}

/// The words of `command` with each `-c` of a database setting left out. A `-c` is the option of
/// the database server, not a shell, only when the service sets no `entrypoint` (so the image
/// runs its own), the first word is the server program `postgres`, and the next word is a
/// setting of the fixed list. Each other `-c` stays, and so does each shell word: `sh -c`,
/// `bash`, `python -c` and an `entrypoint` are refused as before.
fn without_database_options<'a>(service: &Node, command: Vec<&'a str>) -> Vec<&'a str> {
    let database = entrypoint(service).is_empty()
        && command.first().map(|word| program(word)) == Some(DATABASE);
    if !database {
        return command;
    }
    let mut kept = Vec::with_capacity(command.len());
    for (at, word) in command.iter().enumerate() {
        let option = *word == "-c"
            && command
                .get(at + 1)
                .is_some_and(|next| is_database_setting(next));
        if !option {
            kept.push(*word);
        }
    }
    kept
}

/// The inline-code options of the interpreter of `word`, if any: `python3.12` is `python`.
fn inline_options(word: &str) -> Option<(&'static str, &'static [&'static str])> {
    let bare = program(word)
        .trim_end_matches(|character: char| character.is_ascii_digit() || character == '.');
    INLINE
        .iter()
        .find(|(name, _, _)| *name == bare)
        .map(|(_, short, long)| (*short, *long))
}

/// Whether `option` takes inline code: a short cluster such as `-le` with a letter of `short`, or a `long`.
fn is_inline_option(option: &str, short: &str, long: &[&str]) -> bool {
    match option.strip_prefix("--") {
        Some(_) => long
            .iter()
            .any(|name| option == *name || option.starts_with(&format!("{name}="))),
        None => option
            .strip_prefix('-')
            .is_some_and(|letters| letters.chars().any(|letter| short.contains(letter))),
    }
}

fn program(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

/// Whether an interpreter in `words` runs code given in a word, as `perl -e` or `deno eval` do.
fn runs_inline_code(words: &[&str]) -> bool {
    words.iter().enumerate().any(|(at, word)| {
        let after = &words[at + 1..];
        let inline = inline_options(word).is_some_and(|(short, long)| {
            after
                .iter()
                .any(|option| is_inline_option(option, short, long))
        });
        let eval = EVAL.contains(&program(word)) && after.first() == Some(&"eval");
        let awk = AWK.contains(&program(word))
            && (after.iter()).any(|text| AWK_COMMAND.iter().any(|call| text.contains(call)));
        inline || eval || awk
    })
}

pub(crate) fn runs_shell(service: &Node) -> bool {
    let (test, shell) = health(service);
    let command = without_database_options(service, split(service.get("command")));
    let found: Vec<&str> = command.into_iter().chain(test).collect();
    shell || found.iter().copied().any(is_shell) || runs_inline_code(&found)
}

pub(crate) fn sets_mods(service: &Node) -> bool {
    words(service)
        .into_iter()
        .any(|word| MODS.iter().any(|name| word.contains(name)))
}

/// Whether a word gives a value to a secret name; a name that ends with `FILE` names a path, not a secret.
pub(crate) fn secret_literal(service: &Node, is_secret_name: fn(&str) -> bool) -> bool {
    let is_secret =
        |name: &str| is_secret_name(name) && !name.to_ascii_uppercase().ends_with("FILE");
    let found = words(service);
    found.iter().enumerate().any(|(at, word)| {
        let bare = word.trim_start_matches('-');
        match bare.split_once('=') {
            Some((name, value)) => is_secret(name) && !value.is_empty(),
            None => {
                word.starts_with('-')
                    && is_secret(bare)
                    && found.get(at + 1).is_some_and(|next| !next.starts_with('-'))
            }
        }
    })
}
