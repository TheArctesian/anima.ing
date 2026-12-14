//! How a command reaches the TPM: the character device of the kernel, or a stream (the TCP
//! port of `swtpm` in the tests).

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

/// The largest answer of a TPM 2.0 (`TPM_MAX_COMMAND_SIZE` of most TPMs).
const MAX_ANSWER: usize = 4096;

pub trait Transport {
    /// Sends one command and gives its whole answer.
    ///
    /// # Errors
    /// The error of the transport.
    fn transact(&mut self, command: &[u8]) -> io::Result<Vec<u8>>;
}

/// The device of the kernel: each `read` gives one whole answer.
pub struct Device(File);

impl Device {
    /// # Errors
    /// The error of `open`, such as no TPM or no permission on the device.
    pub fn open(path: &Path) -> io::Result<Self> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map(Self)
    }
}

impl Transport for Device {
    fn transact(&mut self, command: &[u8]) -> io::Result<Vec<u8>> {
        self.0.write_all(command)?;
        let mut answer = vec![0; MAX_ANSWER];
        let read = self.0.read(&mut answer)?;
        answer.truncate(read);
        Ok(answer)
    }
}

/// A byte stream: the answer is its header, then the size the header gives.
pub struct Stream<S>(pub S);

impl<S: Read + Write> Transport for Stream<S> {
    fn transact(&mut self, command: &[u8]) -> io::Result<Vec<u8>> {
        self.0.write_all(command)?;
        self.0.flush()?;
        let mut answer = vec![0; 10];
        self.0.read_exact(&mut answer)?;
        let size = u32::from_be_bytes([answer[2], answer[3], answer[4], answer[5]]) as usize;
        if !(10..=MAX_ANSWER).contains(&size) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the TPM's answer is too large",
            ));
        }
        answer.resize(size, 0);
        self.0.read_exact(&mut answer[10..])?;
        Ok(answer)
    }
}
