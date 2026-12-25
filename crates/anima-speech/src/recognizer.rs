//! The recognizer of sherpa-onnx, with one model.

mod library;

use std::ffi::CString;
use std::path::Path;

use zeroize::Zeroizing;

use crate::model::{Model, NETWORKS, TOKENS};
use library::Library;

/// The C library of sherpa-onnx, beside the program.
pub const LIBRARY: &str = if cfg!(target_os = "macos") {
    "libsherpa-onnx-c-api.dylib"
} else {
    "libsherpa-onnx-c-api.so"
};

/// 8 was the fastest number on the computers of the test.
const MAX_THREADS: usize = 8;

#[derive(Debug, thiserror::Error)]
pub enum RecognizerError {
    #[error("the sherpa-onnx library did not load: {0}")]
    Library(#[from] libloading::Error),
    #[error("the sherpa-onnx library is version {0}, and this program needs {expected}", expected = library::VERSION)]
    Version(String),
    #[error("a path of the model has a zero byte")]
    Path,
    #[error("the model did not load")]
    Model,
}

/// The recognizer could not hear the recording.
#[derive(Debug, PartialEq, Eq)]
pub struct Failed;

/// Turns samples into words. The server takes one recording at a time, so this needs no more.
pub trait Hears: Send + 'static {
    /// # Errors
    /// [`Failed`] when the model gives no result.
    fn hear(&mut self, samples: &[f32]) -> Result<Zeroizing<String>, Failed>;
}

pub struct Recognizer(library::Recognizer);

impl Recognizer {
    /// # Errors
    /// [`RecognizerError`] when the library or the model does not load.
    pub fn load(library: &Path, model: &Model) -> Result<Self, RecognizerError> {
        let path = |name: &str| {
            CString::new(model.file(name).into_os_string().into_encoded_bytes())
                .map_err(|_| RecognizerError::Path)
        };
        let [encoder, decoder, joiner] = NETWORKS;
        let files = library::Files {
            encoder: path(encoder)?,
            decoder: path(decoder)?,
            joiner: path(joiner)?,
            tokens: path(TOKENS)?,
        };
        let threads = std::thread::available_parallelism()
            .map_or(1, std::num::NonZero::get)
            .min(MAX_THREADS);
        Library::open(library)?
            .recognizer(&files, threads)
            .map(Self)
    }
}

impl Hears for Recognizer {
    fn hear(&mut self, samples: &[f32]) -> Result<Zeroizing<String>, Failed> {
        // The library fails on a recording that is shorter than one of its windows.
        const SHORTEST: usize = 1600;
        if samples.len() < SHORTEST {
            return Ok(Zeroizing::default());
        }
        self.0.hear(samples)
    }
}
