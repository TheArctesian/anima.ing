//! A device key of kind `hardware` on Linux: an ES256 key of a TPM 2.0, a child of the standard
//! storage key of the owner hierarchy (K10 Section 15.3). This speaks the five TPM 2.0 commands
//! that it needs (`CreatePrimary`, `Create`, `Load`, `Sign`, `FlushContext`) over a
//! [`Transport`], so it needs no system library. The private part leaves the TPM only wrapped by
//! the storage key, which only that TPM can load: a copy of [`Wrapped`] signs nothing elsewhere.
//!
//! Each command uses the password session with an empty value. When the owner hierarchy has an
//! authorization value, the TPM refuses `CreatePrimary` and the daemon uses a key of kind `file`.

mod command;
mod transport;

#[cfg(test)]
mod tests;

use sha2::{Digest as _, Sha256};

use crate::device_key::{PublicKey, Signature};
use command::{Command, Reader};
pub use transport::{Device, Stream, Transport};

/// The path of the resource manager of the kernel.
pub const DEVICE: &str = "/dev/tpmrm0";

const TPM_ST_NO_SESSIONS: u16 = 0x8001;
const TPM_ST_SESSIONS: u16 = 0x8002;
const TPM_ST_HASHCHECK: u16 = 0x8024;
const TPM_CC_CREATE_PRIMARY: u32 = 0x0131;
const TPM_CC_CREATE: u32 = 0x0153;
const TPM_CC_LOAD: u32 = 0x0157;
const TPM_CC_SIGN: u32 = 0x015D;
const TPM_CC_FLUSH_CONTEXT: u32 = 0x0165;
const TPM_RH_OWNER: u32 = 0x4000_0001;
const TPM_RH_NULL: u32 = 0x4000_0007;
const TPM_ALG_AES: u16 = 0x0006;
const TPM_ALG_SHA256: u16 = 0x000B;
const TPM_ALG_NULL: u16 = 0x0010;
const TPM_ALG_ECDSA: u16 = 0x0018;
const TPM_ALG_ECC: u16 = 0x0023;
const TPM_ALG_CFB: u16 = 0x0043;
const TPM_ECC_NIST_P256: u16 = 0x0003;
/// `TPM_RC_RETRY`, `TPM_RC_YIELDED` and `TPM_RC_TESTING`: send the command again.
const RETRY_CODES: [u32; 3] = [0x0922, 0x0908, 0x090A];
const TRIES: usize = 3;

const FIXED_TPM: u32 = 1 << 1;
const FIXED_PARENT: u32 = 1 << 4;
const SENSITIVE_DATA_ORIGIN: u32 = 1 << 5;
const USER_WITH_AUTH: u32 = 1 << 6;
const NO_DA: u32 = 1 << 10;
const RESTRICTED: u32 = 1 << 16;
const DECRYPT: u32 = 1 << 17;
const SIGN: u32 = 1 << 18;

/// Each attribute of the key of the device: it cannot leave this TPM or its parent, the TPM made
/// its private part, it signs, and a wrong use does not count towards the lockout of the TPM.
const KEY_ATTRIBUTES: u32 =
    FIXED_TPM | FIXED_PARENT | SENSITIVE_DATA_ORIGIN | USER_WITH_AUTH | NO_DA | SIGN;
/// The ECC storage key of the TCG provisioning guidance.
const STORAGE_ATTRIBUTES: u32 = FIXED_TPM
    | FIXED_PARENT
    | SENSITIVE_DATA_ORIGIN
    | USER_WITH_AUTH
    | NO_DA
    | RESTRICTED
    | DECRYPT;

#[derive(Debug, thiserror::Error)]
pub enum TpmError {
    #[error("the TPM: {0}")]
    Io(#[from] std::io::Error),
    #[error("the TPM answered with the code {0:#x}")]
    Refused(u32),
    #[error("the TPM's answer does not read")]
    Malformed,
}

/// The key as the daemon keeps it: the private part wrapped by the storage key of this TPM and
/// the public area, each as the TPM gave it.
#[derive(Clone, PartialEq, Eq)]
pub struct Wrapped {
    private: Vec<u8>,
    public: Vec<u8>,
}

impl Wrapped {
    /// The two parts, each after its length in two bytes.
    ///
    /// # Panics
    /// Never: the TPM gives each part in a TPM2B, whose length fits two bytes.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(4 + self.private.len() + self.public.len());
        for part in [&self.private, &self.public] {
            let length = u16::try_from(part.len()).expect("a TPM2B fits two bytes");
            bytes.extend_from_slice(&length.to_be_bytes());
            bytes.extend_from_slice(part);
        }
        bytes
    }

    /// The form of [`Self::to_bytes`] with nothing after it, else `None`.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mut reader = Reader::new(bytes);
        let private = reader.sized()?.to_vec();
        let public = reader.sized()?.to_vec();
        let wrapped = Self { private, public };
        (reader.is_empty() && wrapped.public_key().is_some()).then_some(wrapped)
    }

    /// The public part of the key, from its public area.
    #[must_use]
    pub fn public_key(&self) -> Option<PublicKey> {
        public_point(&self.public)
    }
}

/// A TPM 2.0 behind a transport.
pub struct Tpm<T> {
    transport: T,
}

impl<T: Transport> Tpm<T> {
    pub const fn new(transport: T) -> Self {
        Self { transport }
    }

    /// Makes a new key under the storage key. The storage key is made again from the seed of
    /// the owner hierarchy each time, so it needs no persistent handle.
    ///
    /// # Errors
    /// [`TpmError`] when the TPM refuses or cannot be reached.
    pub fn create_key(&mut self) -> Result<Wrapped, TpmError> {
        let parent = self.create_primary()?;
        let made = self.create(parent);
        self.flush(parent);
        let wrapped = made?;
        wrapped.public_key().ok_or(TpmError::Malformed)?;
        Ok(wrapped)
    }

    /// The ES256 signature of `message` by the key: the TPM signs its SHA-256.
    ///
    /// # Errors
    /// [`TpmError`] when the TPM refuses, cannot be reached, or does not have the storage key
    /// that wrapped this key (a cleared TPM or another computer).
    pub fn sign(&mut self, key: &Wrapped, message: &[u8]) -> Result<Signature, TpmError> {
        let digest: [u8; 32] = Sha256::digest(message).into();
        let parent = self.create_primary()?;
        let loaded = self.load(parent, key);
        self.flush(parent);
        let handle = loaded?;
        let signed = self.sign_digest(handle, &digest);
        self.flush(handle);
        signed
    }

    fn create_primary(&mut self) -> Result<u32, TpmError> {
        let mut command = Command::sessions(TPM_CC_CREATE_PRIMARY, &[TPM_RH_OWNER]);
        empty_sensitive(&mut command);
        command.sized(&storage_template());
        command.u16(0);
        command.u32(0);
        let answer = self.run(&command.finish())?;
        let mut reader = Reader::new(&answer);
        reader.u32().ok_or(TpmError::Malformed)
    }

    fn create(&mut self, parent: u32) -> Result<Wrapped, TpmError> {
        let mut command = Command::sessions(TPM_CC_CREATE, &[parent]);
        empty_sensitive(&mut command);
        command.sized(&key_template());
        command.u16(0);
        command.u32(0);
        let answer = self.run(&command.finish())?;
        let mut reader = Reader::new(&answer);
        let size = reader.u32().ok_or(TpmError::Malformed)?;
        let mut params = Reader::new(reader.take(size as usize).ok_or(TpmError::Malformed)?);
        let private = params.sized().ok_or(TpmError::Malformed)?.to_vec();
        let public = params.sized().ok_or(TpmError::Malformed)?.to_vec();
        Ok(Wrapped { private, public })
    }

    fn load(&mut self, parent: u32, key: &Wrapped) -> Result<u32, TpmError> {
        let mut command = Command::sessions(TPM_CC_LOAD, &[parent]);
        command.sized(&key.private);
        command.sized(&key.public);
        let answer = self.run(&command.finish())?;
        Reader::new(&answer).u32().ok_or(TpmError::Malformed)
    }

    fn sign_digest(&mut self, handle: u32, digest: &[u8; 32]) -> Result<Signature, TpmError> {
        let mut command = Command::sessions(TPM_CC_SIGN, &[handle]);
        command.sized(digest);
        command.u16(TPM_ALG_ECDSA);
        command.u16(TPM_ALG_SHA256);
        command.u16(TPM_ST_HASHCHECK);
        command.u32(TPM_RH_NULL);
        command.u16(0);
        let answer = self.run(&command.finish())?;
        let mut reader = Reader::new(&answer);
        let _size = reader.u32().ok_or(TpmError::Malformed)?;
        let (algorithm, hash) = (reader.u16(), reader.u16());
        if algorithm != Some(TPM_ALG_ECDSA) || hash != Some(TPM_ALG_SHA256) {
            return Err(TpmError::Malformed);
        }
        let mut signature = [0; 64];
        for half in signature.chunks_mut(32) {
            let value = reader.sized().ok_or(TpmError::Malformed)?;
            let value = strip(value);
            if value.len() > 32 {
                return Err(TpmError::Malformed);
            }
            half[32 - value.len()..].copy_from_slice(value);
        }
        Ok(Signature(signature))
    }

    /// A handle that is not flushed stays in the TPM until the resource manager closes the
    /// file, so an error here is not one of the caller's.
    fn flush(&mut self, handle: u32) {
        let mut command = Command::new(TPM_ST_NO_SESSIONS, TPM_CC_FLUSH_CONTEXT);
        command.u32(handle);
        let _ = self.run(&command.finish());
    }

    /// The answer after its header, or the code of a refusal.
    fn run(&mut self, command: &[u8]) -> Result<Vec<u8>, TpmError> {
        for _ in 0..TRIES {
            let answer = self.transport.transact(command)?;
            let mut reader = Reader::new(&answer);
            let (_tag, size, code) = (reader.u16(), reader.u32(), reader.u32());
            let (Some(size), Some(code)) = (size, code) else {
                return Err(TpmError::Malformed);
            };
            if size as usize != answer.len() {
                return Err(TpmError::Malformed);
            }
            if RETRY_CODES.contains(&code) {
                continue;
            }
            if code != 0 {
                return Err(TpmError::Refused(code));
            }
            return Ok(answer[10..].to_vec());
        }
        Err(TpmError::Refused(RETRY_CODES[0]))
    }
}

/// `TPM2B_SENSITIVE_CREATE` with no authorization value and no data.
fn empty_sensitive(command: &mut Command) {
    command.u16(4);
    command.u16(0);
    command.u16(0);
}

fn storage_template() -> Vec<u8> {
    let mut area = Command::area();
    area.u16(TPM_ALG_ECC);
    area.u16(TPM_ALG_SHA256);
    area.u32(STORAGE_ATTRIBUTES);
    area.u16(0);
    area.u16(TPM_ALG_AES);
    area.u16(128);
    area.u16(TPM_ALG_CFB);
    area.u16(TPM_ALG_NULL);
    area.u16(TPM_ECC_NIST_P256);
    area.u16(TPM_ALG_NULL);
    area.sized(&[0; 32]);
    area.sized(&[0; 32]);
    area.into_bytes()
}

fn key_template() -> Vec<u8> {
    let mut area = Command::area();
    area.u16(TPM_ALG_ECC);
    area.u16(TPM_ALG_SHA256);
    area.u32(KEY_ATTRIBUTES);
    area.u16(0);
    area.u16(TPM_ALG_NULL);
    area.u16(TPM_ALG_ECDSA);
    area.u16(TPM_ALG_SHA256);
    area.u16(TPM_ECC_NIST_P256);
    area.u16(TPM_ALG_NULL);
    area.u16(0);
    area.u16(0);
    area.into_bytes()
}

/// The point of an ECC public area of the form of [`key_template`], with its attributes.
fn public_point(area: &[u8]) -> Option<PublicKey> {
    let mut reader = Reader::new(area);
    if reader.u16()? != TPM_ALG_ECC || reader.u16()? != TPM_ALG_SHA256 {
        return None;
    }
    if reader.u32()? != KEY_ATTRIBUTES {
        return None;
    }
    reader.sized()?;
    let parameters = [
        TPM_ALG_NULL,
        TPM_ALG_ECDSA,
        TPM_ALG_SHA256,
        TPM_ECC_NIST_P256,
        TPM_ALG_NULL,
    ];
    for expected in parameters {
        if reader.u16()? != expected {
            return None;
        }
    }
    let mut point = vec![0x04];
    for _ in 0..2 {
        let value = strip(reader.sized()?);
        if value.len() > 32 {
            return None;
        }
        point.extend(std::iter::repeat_n(0, 32 - value.len()));
        point.extend_from_slice(value);
    }
    if !reader.is_empty() {
        return None;
    }
    PublicKey::from_point(&point)
}

/// A big-endian number with its leading zero bytes left out.
fn strip(value: &[u8]) -> &[u8] {
    let first = value
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(value.len());
    &value[first..]
}
