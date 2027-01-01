//! How a run gets an API key in place of a login file (THR-344, task TH257; K12 Section 7.1). Claude Code
//! reads the key from one variable of its own environment, and Codex from its login file. The key is
//! never an argument, and no other child of the runner gets it.

use anima_runner_channel::{
    message::{
        Program,
        from_hub::{SignInCopy, SignInForm},
    },
    secret::is_api_key,
};
use serde::Serialize;
use zeroize::Zeroizing;

/// A variable of the environment of one program. It has no `Debug`: its value is a secret.
pub struct Variable {
    pub name: &'static str,
    pub value: Zeroizing<String>,
}

/// Where the program reads the key.
pub enum Taken {
    Variable(Variable),
    /// The bytes of its login file.
    LoginFile(Zeroizing<Vec<u8>>),
}

/// Whether `program` reads a key from its environment, so that its run can have no login file.
#[must_use]
pub const fn in_environment(program: Program) -> bool {
    matches!(program, Program::ClaudeCode)
}

/// The login file of Codex for a key, as `codex login --with-api-key` writes it.
#[derive(Serialize)]
struct CodexLogin<'key> {
    auth_mode: &'static str,
    #[serde(rename = "OPENAI_API_KEY")]
    key: &'key str,
}

/// The place of the key `bytes` for `program`; `None` for bytes that are not a key.
#[must_use]
pub fn taken(program: Program, bytes: &[u8]) -> Option<Taken> {
    if !is_api_key(bytes) {
        return None;
    }
    let key = std::str::from_utf8(bytes).ok()?;
    match program {
        Program::ClaudeCode => Some(Taken::Variable(Variable {
            name: "ANTHROPIC_API_KEY",
            value: Zeroizing::new(key.to_owned()),
        })),
        Program::Codex => {
            // Room for each byte as an escape, so the buffer never moves and leaves no copy.
            let mut file = Zeroizing::new(Vec::with_capacity(64 + 2 * key.len()));
            let login = CodexLogin {
                auth_mode: "apikey",
                key,
            };
            serde_json::to_writer(&mut *file, &login).ok()?;
            Some(Taken::LoginFile(file))
        }
    }
}

/// The login file that an API key becomes and the variable that holds the key, each only for the
/// program that takes it so; neither for a login file.
pub type Login = (Option<Zeroizing<Vec<u8>>>, Option<Variable>);

/// What `program` gets in place of the bytes of `sign_in`; `None` for a key that is not one.
#[must_use]
pub fn login(program: Program, sign_in: &SignInCopy) -> Option<Login> {
    match sign_in.form {
        SignInForm::LoginFile => Some((None, None)),
        SignInForm::ApiKey => match taken(program, sign_in.bytes.expose())? {
            Taken::LoginFile(file) => Some((Some(file), None)),
            Taken::Variable(variable) => Some((Some(Zeroizing::default()), Some(variable))),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thr_344_each_program_reads_the_key_in_the_way_of_its_vendor() {
        let Some(Taken::Variable(variable)) = taken(Program::ClaudeCode, b"sk-ant-fake") else {
            panic!("a variable")
        };
        assert!(in_environment(Program::ClaudeCode) && !in_environment(Program::Codex));
        assert_eq!(
            (variable.name, variable.value.as_str()),
            ("ANTHROPIC_API_KEY", "sk-ant-fake")
        );
        let Some(Taken::LoginFile(file)) = taken(Program::Codex, b"sk-\"fake\\") else {
            panic!("a login file")
        };
        let read: serde_json::Value = serde_json::from_slice(&file).expect("one object");
        assert_eq!(
            read,
            serde_json::json!({"auth_mode": "apikey", "OPENAI_API_KEY": "sk-\"fake\\"})
        );
    }

    #[test]
    fn thr_344_bytes_that_are_not_a_key_go_to_no_program() {
        for bad in [&b""[..], b"line\n", "k\u{e9}y".as_bytes(), &[b'k'; 4097]] {
            for program in Program::ALL {
                assert!(taken(program, bad).is_none());
            }
        }
    }
}
