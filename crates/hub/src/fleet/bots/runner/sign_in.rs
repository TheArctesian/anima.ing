//! The plain sign-in of an agent program and its sealed form (THR-264, SEC-003, LOG-007).
//!
//! The plain bytes are readable only inside the runner of the hub: [`SignIn::expose`] is visible
//! to `runner` alone, so no GraphQL type, MCP tool, log line, error or event can reach them. The
//! type implements no `Debug`, `Display`, `Clone`, `Serialize` or `PartialEq`. The sealed form
//! is made with the credential key of the hub ([`Vault`]), bound to the program and to the node
//! that the copy came from, so a sealed value moved to a different row does not open.

use crate::{
    fleet::{
        bots::model::Program,
        credentials::{self, Sealed, Secret, Vault},
    },
    ids::DeviceId,
};

/// The largest sign-in that the hub keeps: a login file of a program is a few kilobytes.
pub const LARGEST: usize = 64 * 1024;

const CONTEXT: &str = "bots.hub_sign_ins";

/// Why a sign-in was refused before it was sealed. Fixed words: never a byte of it.
#[derive(Debug, thiserror::Error)]
pub enum Refused {
    #[error("the sign-in is empty")]
    Empty,
    #[error("the sign-in is larger than 64 KiB")]
    TooLarge,
}

/// The plain sign-in of one program: the bytes of its login file. Zeroed on drop.
pub struct SignIn(Secret);

impl SignIn {
    /// Takes the bytes that a node sent.
    ///
    /// # Errors
    /// [`Refused`] for an empty sign-in or one larger than [`LARGEST`].
    pub fn new(bytes: Vec<u8>) -> Result<Self, Refused> {
        let secret = Secret::new(bytes);
        match secret.expose().len() {
            0 => Err(Refused::Empty),
            length if length > LARGEST => Err(Refused::TooLarge),
            _ => Ok(Self(secret)),
        }
    }

    /// The plain bytes, for the runner only. Never log, print or keep a copy of them.
    pub(in crate::fleet::bots::runner) fn expose(&self) -> &[u8] {
        self.0.expose()
    }

    /// Seals the sign-in for the row of `program`, copied from `device`.
    ///
    /// # Errors
    /// [`credentials::Error::Random`] when the OS random source gives no nonce.
    pub(in crate::fleet::bots) fn seal(
        &self,
        vault: &Vault,
        (program, device): (Program, DeviceId),
    ) -> Result<Sealed, credentials::Error> {
        vault.seal(&self.0, &context(program, device))
    }
}

/// Opens the sealed sign-in of the row of `program` and `device`.
///
/// # Errors
/// [`credentials::Error::WrongKey`] or [`credentials::Error::Decrypt`] for a value that a different
/// key sealed, that was changed, or that belongs to a different program or node.
pub(in crate::fleet::bots::runner) fn open(
    vault: &Vault,
    sealed: &Sealed,
    (program, device): (Program, DeviceId),
) -> Result<SignIn, credentials::Error> {
    vault.open(sealed, &context(program, device)).map(SignIn)
}

/// `bots.hub_sign_ins:<program>:<device>`.
fn context(program: Program, device: DeviceId) -> Vec<u8> {
    format!("{CONTEXT}:{}:{device}", program.as_str()).into_bytes()
}
