//! The big-endian form of TPM 2.0 commands and answers.

use super::{TPM_ST_NO_SESSIONS, TPM_ST_SESSIONS};

/// `TPM_RS_PW`: the password session.
const TPM_RS_PW: u32 = 0x4000_0009;

pub struct Command {
    bytes: Vec<u8>,
}

impl Command {
    pub fn new(tag: u16, code: u32) -> Self {
        let mut command = Self {
            bytes: Vec::with_capacity(256),
        };
        command.u16(tag);
        command.u32(0);
        command.u32(code);
        command
    }

    /// A command with its handles and one password session with an empty value.
    pub fn sessions(code: u32, handles: &[u32]) -> Self {
        let mut command = Self::new(TPM_ST_SESSIONS, code);
        for handle in handles {
            command.u32(*handle);
        }
        command.u32(9);
        command.u32(TPM_RS_PW);
        command.u16(0);
        command.bytes.push(0);
        command.u16(0);
        command
    }

    /// A structure with no header, such as a public area.
    pub const fn area() -> Self {
        Self { bytes: Vec::new() }
    }

    pub fn u16(&mut self, value: u16) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    pub fn u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    /// A `TPM2B`: the length in two bytes, then the bytes.
    pub fn sized(&mut self, value: &[u8]) {
        self.u16(u16::try_from(value.len()).expect("a TPM2B fits two bytes"));
        self.bytes.extend_from_slice(value);
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    /// The command with its size written in.
    pub fn finish(mut self) -> Vec<u8> {
        let size = u32::try_from(self.bytes.len()).expect("a command fits four bytes");
        self.bytes[2..6].copy_from_slice(&size.to_be_bytes());
        debug_assert!(matches!(
            u16::from_be_bytes([self.bytes[0], self.bytes[1]]),
            TPM_ST_SESSIONS | TPM_ST_NO_SESSIONS
        ));
        self.bytes
    }
}

pub struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { rest: bytes }
    }

    pub const fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }

    pub fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        if self.rest.len() < count {
            return None;
        }
        let (taken, rest) = self.rest.split_at(count);
        self.rest = rest;
        Some(taken)
    }

    pub fn u16(&mut self) -> Option<u16> {
        Some(u16::from_be_bytes(self.take(2)?.try_into().ok()?))
    }

    pub fn u32(&mut self) -> Option<u32> {
        Some(u32::from_be_bytes(self.take(4)?.try_into().ok()?))
    }

    pub fn sized(&mut self) -> Option<&'a [u8]> {
        let length = self.u16()?;
        self.take(usize::from(length))
    }
}
