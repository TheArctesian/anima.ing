use serde::{Serialize, Serializer, ser::SerializeStruct};

/// Fixed text only: no path, no words and no OS text (LOG-007).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum VoiceError {
    #[error("only the main window may change voice control")]
    Caller,
    #[error("this build of Anima does not carry the microphone program")]
    NoMicrophoneProgram,
    #[error("the microphone program did not start")]
    MicrophoneProgram,
    #[error("the microphone is off for Anima")]
    MicrophoneOff,
    #[error("the microphone did not open")]
    NoMicrophone,
    #[error("the daemon of this Mac does not have voice models; update it")]
    Daemon,
    #[error("the voice models did not change")]
    Models,
    #[error("the choice could not be saved")]
    Save,
    #[error("System Settings did not open")]
    Settings,
}

impl VoiceError {
    /// Stable code the client switches on.
    pub fn code(self) -> &'static str {
        match self {
            Self::Caller => "caller",
            Self::NoMicrophoneProgram => "no_microphone_program",
            Self::MicrophoneProgram => "microphone_program",
            Self::MicrophoneOff => "microphone_off",
            Self::NoMicrophone => "no_microphone",
            Self::Daemon => "daemon",
            Self::Models => "models",
            Self::Save => "save",
            Self::Settings => "settings",
        }
    }
}

impl Serialize for VoiceError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("VoiceError", 2)?;
        out.serialize_field("code", self.code())?;
        out.serialize_field("message", &self.to_string())?;
        out.end()
    }
}
