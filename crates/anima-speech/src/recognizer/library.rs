//! The C interface of sherpa-onnx 2.0.4 (`c-api.h`): only the parts for a transducer and one whole recording.
#![expect(unsafe_code, reason = "sherpa-onnx has a C interface only")]

use std::ffi::{CStr, CString, c_char, c_float, c_int, c_void};
use std::path::Path;
use std::ptr::{NonNull, null};

use libloading::Library as Loaded;
use zeroize::Zeroizing;

use super::{Failed, RecognizerError};

/// The layout below is that of this version only.
pub const VERSION: &str = "2.0.4";
const SAMPLE_RATE: c_int = 16_000;

type Text = *const c_char;

/// `SherpaOnnxOfflineRecognizerConfig`. The members that this program leaves empty are blocks of zeros, which the library
/// reads as "not set".
#[repr(C)]
struct Config {
    sample_rate: c_int,
    feature_dim: c_int,
    encoder: Text,
    decoder: Text,
    joiner: Text,
    /// `paraformer` to `tdnn`.
    other_models: [Text; 9],
    tokens: Text,
    threads: c_int,
    debug: c_int,
    provider: Text,
    model_type: Text,
    /// `modeling_unit` to `kaldi`.
    more_models: [Text; 49],
    /// `lm_config`.
    language_model: [Text; 2],
    decoding_method: Text,
    /// `max_active_paths` to `ctc_fst_decoder_config`.
    decoding: [Text; 11],
}

const _: () = {
    assert!(size_of::<Config>() == 640);
    assert!(std::mem::offset_of!(Config, tokens) == 8 + 96);
    assert!(std::mem::offset_of!(Config, threads) == 8 + 104);
    assert!(std::mem::offset_of!(Config, provider) == 8 + 112);
    assert!(std::mem::offset_of!(Config, model_type) == 8 + 120);
    assert!(std::mem::offset_of!(Config, decoding_method) == 544);
};

/// The first members of `SherpaOnnxOfflineRecognizerResult`, up to the last one that has words.
#[repr(C)]
struct Heard {
    text: *mut c_char,
    timestamps: *const c_float,
    count: c_int,
    tokens: *mut c_char,
    token_list: *const *mut c_char,
    json: *mut c_char,
}

pub struct Files {
    pub encoder: CString,
    pub decoder: CString,
    pub joiner: CString,
    pub tokens: CString,
}

#[derive(Clone, Copy)]
struct Calls {
    create: unsafe extern "C" fn(*const Config) -> *const c_void,
    destroy: unsafe extern "C" fn(*const c_void),
    stream: unsafe extern "C" fn(*const c_void) -> *const c_void,
    end_stream: unsafe extern "C" fn(*const c_void),
    accept: unsafe extern "C" fn(*const c_void, c_int, *const c_float, c_int),
    decode: unsafe extern "C" fn(*const c_void, *const c_void),
    result: unsafe extern "C" fn(*const c_void) -> *const Heard,
    end_result: unsafe extern "C" fn(*const Heard),
}

pub struct Library {
    calls: Calls,
    /// Keeps the code of `calls` in memory.
    _loaded: Loaded,
}

impl Library {
    pub fn open(path: &Path) -> Result<Self, RecognizerError> {
        // SAFETY: the daemon checked the hash of the release that has this library beside the program; its start code has
        // no conditions.
        let loaded = unsafe { Loaded::new(path)? };
        // SAFETY: the function has this type in each version, and its text is a constant of the library.
        let version = unsafe {
            let version =
                loaded.get::<unsafe extern "C" fn() -> Text>(b"SherpaOnnxGetVersionStr\0")?;
            CStr::from_ptr(version()).to_string_lossy().into_owned()
        };
        if version != VERSION {
            return Err(RecognizerError::Version(version));
        }
        // SAFETY: each type is the one of `c-api.h` of `VERSION`, and `loaded` lives as long as the calls.
        let calls = unsafe {
            Calls {
                create: *loaded.get(b"SherpaOnnxCreateOfflineRecognizer\0")?,
                destroy: *loaded.get(b"SherpaOnnxDestroyOfflineRecognizer\0")?,
                stream: *loaded.get(b"SherpaOnnxCreateOfflineStream\0")?,
                end_stream: *loaded.get(b"SherpaOnnxDestroyOfflineStream\0")?,
                accept: *loaded.get(b"SherpaOnnxAcceptWaveformOffline\0")?,
                decode: *loaded.get(b"SherpaOnnxDecodeOfflineStream\0")?,
                result: *loaded.get(b"SherpaOnnxGetOfflineStreamResult\0")?,
                end_result: *loaded.get(b"SherpaOnnxDestroyOfflineRecognizerResult\0")?,
            }
        };
        Ok(Self {
            calls,
            _loaded: loaded,
        })
    }

    pub fn recognizer(self, files: &Files, threads: usize) -> Result<Recognizer, RecognizerError> {
        let config = Config {
            sample_rate: SAMPLE_RATE,
            feature_dim: 80,
            encoder: files.encoder.as_ptr(),
            decoder: files.decoder.as_ptr(),
            joiner: files.joiner.as_ptr(),
            other_models: [null(); 9],
            tokens: files.tokens.as_ptr(),
            threads: c_int::try_from(threads).unwrap_or(1),
            debug: 0,
            provider: c"cpu".as_ptr(),
            model_type: c"nemo_transducer".as_ptr(),
            more_models: [null(); 49],
            language_model: [null(); 2],
            decoding_method: c"greedy_search".as_ptr(),
            decoding: [null(); 11],
        };
        // SAFETY: `config` has the layout of the library, and each text lives until the call ends.
        let made = unsafe { (self.calls.create)(&raw const config) };
        let made = NonNull::new(made.cast_mut()).ok_or(RecognizerError::Model)?;
        Ok(Recognizer {
            made,
            library: self,
        })
    }
}

pub struct Recognizer {
    made: NonNull<c_void>,
    library: Library,
}

// SAFETY: the library ties a recognizer to no thread, and `&mut self` permits one call at a time.
unsafe impl Send for Recognizer {}

impl Drop for Recognizer {
    fn drop(&mut self) {
        // SAFETY: `made` came from `create` and ends here only, before the library does.
        unsafe { (self.library.calls.destroy)(self.made.as_ptr()) };
    }
}

impl Recognizer {
    pub fn hear(&mut self, samples: &[f32]) -> Result<Zeroizing<String>, Failed> {
        let length = c_int::try_from(samples.len()).map_err(|_| Failed)?;
        let calls = self.library.calls;
        // SAFETY: the stream belongs to this recognizer, the samples live through the calls with their true length, and
        // the stream and the result end once each.
        unsafe {
            let stream = (calls.stream)(self.made.as_ptr());
            if stream.is_null() {
                return Err(Failed);
            }
            (calls.accept)(stream, SAMPLE_RATE, samples.as_ptr(), length);
            (calls.decode)(self.made.as_ptr(), stream);
            let heard = (calls.result)(stream);
            let text = heard.as_ref().map(|heard| take(heard));
            if !heard.is_null() {
                (calls.end_result)(heard);
            }
            (calls.end_stream)(stream);
            text.flatten().ok_or(Failed)
        }
    }
}

/// Copies the words, then writes zeros over each text of the result, which the library frees as it is.
///
/// # Safety
/// `heard` is a result of the library that did not end.
unsafe fn take(heard: &Heard) -> Option<Zeroizing<String>> {
    if heard.text.is_null() {
        return None;
    }
    // SAFETY: each text of a result is null or ends with a zero byte, and is in memory of the result that can change.
    unsafe {
        let text = CStr::from_ptr(heard.text).to_str().ok().map(str::trim);
        let text = text.map(|text| Zeroizing::new(text.to_owned()));
        for index in 0..usize::try_from(heard.count).unwrap_or(0) {
            if !heard.token_list.is_null() {
                clear(*heard.token_list.add(index));
            }
        }
        clear(heard.text);
        clear(heard.json);
        text
    }
}

/// # Safety
/// `text` is null or ends with a zero byte, in memory that can change.
unsafe fn clear(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: the condition of this function; each write is volatile, so the compiler keeps it.
    unsafe {
        let mut at = text;
        while *at != 0 {
            at.write_volatile(0);
            at = at.add(1);
        }
    }
}
