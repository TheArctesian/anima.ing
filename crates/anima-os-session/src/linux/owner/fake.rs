//! A program of a test in place of an installed one. It writes down each call.
use super::Owner;
use serde_json::{Value, json};
use std::{fs, path::PathBuf, process::Command};
use tempfile::TempDir;

pub struct Fake {
    folder: TempDir,
    path: PathBuf,
}

impl Fake {
    /// `body` is shell text that answers; `$input` holds what the program was given.
    pub fn new(body: &str) -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let path = folder.path().join("program");
        let fake = Self { folder, path };
        let folder = fake.folder.path().display();
        let text = format!(
            "#!/bin/sh\ninput=$(cat)\nprintf '%s' \"$*\" >{folder}/$$.words\n\
             printf '%s' \"$input\" >{folder}/$$.input\n{body}\n"
        );
        // Another process writes the file: while a test beside this one starts a program, that
        // program holds each file that is open for writing here, and Linux then refuses to run it.
        let write = "printf '%s' \"$2\" >\"$1\" && chmod 755 \"$1\"";
        let written = Command::new("/bin/sh")
            .args(["-c", write, "sh"])
            .arg(&fake.path)
            .arg(text)
            .status();
        assert!(written.expect("shell").success());
        fake
    }

    pub fn done(data: &Value) -> Self {
        Self::says(&json!({"version":1,"ok":true,"data":data}))
    }

    pub fn says(reply: &Value) -> Self {
        Self::new(&format!("printf '%s' '{reply}'"))
    }

    pub fn refuses(code: &str) -> Self {
        let error = json!({"code":code,"message":"text of the program"});
        let reply = json!({"version":1,"ok":false,"error":error});
        Self::new(&format!("printf '%s' '{reply}'; exit 1"))
    }

    pub fn absent() -> Self {
        let fake = Self::new("");
        fs::remove_file(&fake.path).expect("remove");
        fake
    }

    pub fn program(&self) -> &str {
        self.path.to_str().expect("path")
    }

    /// `installed`, with this program in place of its own.
    pub fn owner(&self, installed: &Owner<'static>) -> Owner<'_> {
        Owner {
            program: self.program(),
            ..*installed
        }
    }

    /// The words of each call with its input, in the order of the words and the input.
    pub fn calls(&self) -> Vec<(String, Value)> {
        let files = fs::read_dir(self.folder.path()).expect("folder");
        let paths = files.map(|file| file.expect("file").path());
        let mut calls: Vec<_> = paths
            .filter(|path| path.extension().is_some_and(|end| end == "words"))
            .map(|path| {
                let words = fs::read_to_string(&path).expect("words");
                let input = fs::read(path.with_extension("input")).expect("input");
                (words, serde_json::from_slice(&input).expect("JSON"))
            })
            .collect();
        calls.sort_by_key(|(words, input)| format!("{words} {input}"));
        calls
    }
}
