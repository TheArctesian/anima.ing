//! The runtime `anima_speech` (`contracts/compute/voice-models.md`, Sections 6.1 and 7): one recording in, its words
//! out, on this computer only. Neither the audio nor the words go to an output, a log or a file (VOC-005).

pub mod arguments;
pub mod model;
mod onnx;
pub mod recognizer;
pub mod server;
