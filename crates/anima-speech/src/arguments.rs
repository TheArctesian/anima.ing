//! The command line: a port and a folder. The key comes in the environment, because other users can read arguments.

use std::path::PathBuf;

pub const KEY_VARIABLE: &str = "ANIMA_SPEECH_KEY";

#[derive(Debug, PartialEq, Eq)]
pub struct Arguments {
    pub port: u16,
    pub model: PathBuf,
}

impl Arguments {
    /// `None` for a word that is missing, unknown or given twice.
    #[must_use]
    pub fn read(words: &mut impl Iterator<Item = String>) -> Option<Self> {
        let (mut port, mut model) = (None, None);
        while let Some(word) = words.next() {
            let value = words.next()?;
            let twice = match word.as_str() {
                "--port" => port.replace(value.parse().ok()?).is_some(),
                "--model" => model.replace(PathBuf::from(value)).is_some(),
                _ => return None,
            };
            if twice {
                return None;
            }
        }
        Some(Self {
            port: port?,
            model: model?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Option<Arguments> {
        Arguments::read(&mut line.split(' ').map(str::to_owned))
    }

    #[test]
    fn the_daemon_starts_this_program() {
        use daemon_core::model_work::command::{SPEECH_KEY_VARIABLE, speech_arguments};
        let words = speech_arguments(41004, std::path::Path::new("/a model"));
        let read = Arguments::read(&mut words.into_iter()).expect("the words of the daemon");
        assert_eq!(read.model, PathBuf::from("/a model"));
        assert_eq!(KEY_VARIABLE, SPEECH_KEY_VARIABLE);
        assert_eq!(
            crate::server::PATH,
            daemon_core::model_work::router::probe::speech::PATH
        );
    }

    #[test]
    fn only_a_port_and_a_folder_read() {
        let read_well = read("--model /m --port 41004").expect("both words");
        assert_eq!(
            (read_well.port, read_well.model),
            (41004, PathBuf::from("/m"))
        );
        for wrong in [
            "--port 41004",
            "--port 1 --port 2 --model /m",
            "--port x --model /m",
            "--host 0.0.0.0 --port 1 --model /m",
        ] {
            assert_eq!(read(wrong), None, "{wrong}");
        }
    }
}
