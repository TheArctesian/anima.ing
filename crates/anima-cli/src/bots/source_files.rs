//! The files of a bot source on this computer, for `anima code bot import` (THR-292). Only the
//! files that the source reads leave this computer. A file whose name may hold a secret is never
//! opened, a link is never followed, and no folder is read deeper than the source keeps its files.
//! The hub applies the same rules again; these keep the request small and the secrets at home.

use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::Deserialize;

use crate::failure::Failure;

/// K1 `BotImportFile`: at most 200 files and 256 KiB each.
pub const MOST_FILES: usize = 200;
pub const MOST_FILE_BYTES: u64 = 256 * 1024;
/// The hub takes a request of at most 1 MiB; the files must leave room for the rest of it.
pub const MOST_REQUEST_BYTES: usize = 1024 * 1024 - 16 * 1024;
/// The most entries read from one folder: a folder of a source holds a few dozen.
const MOST_ENTRIES: usize = 10_000;

/// K1 `BotImportSource`: the app that wrote the definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, JsonSchema, clap::ValueEnum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Source {
    ClaudeCodeAgent,
    CodexAgent,
    GithubWorkflow,
    Hermes,
    Openclaw,
    Orca,
    GrokAgent,
    CopilotAgent,
    OpencodeAgent,
    Anima,
}

impl Source {
    /// The folder of a repository that holds the files of this source; empty for the root.
    const fn folder(self) -> &'static str {
        match self {
            Self::ClaudeCodeAgent => ".claude/agents",
            Self::CodexAgent => ".codex/agents",
            Self::GithubWorkflow => ".github/workflows",
            Self::GrokAgent => ".grok/agents",
            Self::CopilotAgent => ".github/agents",
            Self::OpencodeAgent => ".opencode/agents",
            Self::Hermes | Self::Openclaw | Self::Orca | Self::Anima => "",
        }
    }

    /// The folders under the chosen folder that hold a file of this source, the folder first.
    const fn subfolders(self) -> &'static [&'static str] {
        match self {
            Self::Hermes | Self::Openclaw => &["", "cron"],
            Self::Orca => &["", "dev.orca.bot-sharing"],
            _ => &[""],
        }
    }

    /// True when this source reads the file at `path`, relative to the chosen folder.
    #[must_use]
    pub fn wants(self, path: &str) -> bool {
        let name = file_name(path);
        match self {
            Self::ClaudeCodeAgent | Self::GrokAgent | Self::CopilotAgent | Self::OpencodeAgent => {
                has_extension(name, "md")
            }
            Self::CodexAgent => has_extension(name, "toml"),
            Self::GithubWorkflow => has_extension(name, "yml") || has_extension(name, "yaml"),
            Self::Hermes => name == "SOUL.md" || path == "cron/jobs.json",
            Self::Openclaw => matches!(name, "SOUL.md" | "IDENTITY.md") || path == "cron/jobs.json",
            Self::Orca => name == "SOUL.md" || path == "dev.orca.bot-sharing/bot.json",
            Self::Anima => has_extension(name, "json"),
        }
    }
}

/// One file to send: its path relative to the chosen folder, and its text.
pub struct SourceFile {
    pub path: String,
    pub text: String,
}

/// The text of a file is never printed, not even in a test failure.
impl std::fmt::Debug for SourceFile {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SourceFile")
            .field("path", &self.path)
            .field("bytes", &self.text.len())
            .finish()
    }
}

/// The files to send, and the files that stay on this computer with the reason.
#[derive(Debug, Default)]
pub struct Gathered {
    pub files: Vec<SourceFile>,
    pub skipped: Vec<(String, String)>,
    request_bytes: usize,
}

/// True when the name of the file, or a folder above it, says that it may hold a secret.
#[must_use]
pub fn may_hold_a_secret(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let name = file_name(&lower);
    let in_secret_folder = (lower.split(['/', '\\']).rev().skip(1))
        .any(|folder| matches!(folder, "credentials" | "sessions" | "vault"));
    in_secret_folder
        || name.starts_with(".env")
        || (name.starts_with("auth") && has_extension(name, "json"))
        || name.contains("token")
        || name.contains("credential")
        || has_extension(name, "pem")
        || has_extension(name, "key")
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn has_extension(name: &str, extension: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}

/// Reads the files of `source` that `paths` name: a file by itself, or a folder of the source.
/// A folder that holds the folder of the source (for example a repository with `.claude/agents`)
/// is read there.
///
/// # Errors
/// [`Failure::Input`] for a path that cannot be read; [`Failure::Usage`] when the files are more
/// than one request may carry.
pub fn gather(source: Source, paths: &[PathBuf]) -> Result<Gathered, Failure> {
    let mut gathered = Gathered::default();
    for path in paths {
        let kind = fs::symlink_metadata(path).map_err(|error| unreadable(path, &error))?;
        if kind.is_file() {
            let shown = path.to_string_lossy();
            let name = file_name(&shown).to_owned();
            let secret = may_hold_a_secret(&shown);
            gathered.add(&name, path, secret)?;
        } else if kind.is_dir() {
            let base = chosen_folder(source, path);
            for sub in source.subfolders() {
                gathered.add_folder(source, &base, sub)?;
            }
        } else {
            let shown = path.display().to_string();
            gathered.skip(&shown, "a link, which anima does not follow");
        }
    }
    Ok(gathered)
}

fn chosen_folder(source: Source, path: &Path) -> PathBuf {
    let inner = path.join(source.folder());
    let is_folder = fs::symlink_metadata(&inner).is_ok_and(|kind| kind.is_dir());
    if source.folder().is_empty() || !is_folder {
        path.to_path_buf()
    } else {
        inner
    }
}

fn unreadable(path: &Path, error: &std::io::Error) -> Failure {
    Failure::Input {
        what: path.display().to_string(),
        reason: error.kind().to_string(),
    }
}

impl Gathered {
    fn skip(&mut self, path: &str, reason: &str) {
        self.skipped.push((path.to_owned(), reason.to_owned()));
    }

    fn add_folder(&mut self, source: Source, base: &Path, sub: &str) -> Result<(), Failure> {
        let folder = base.join(sub);
        let is_folder = fs::symlink_metadata(&folder).is_ok_and(|kind| kind.is_dir());
        if !is_folder {
            return Ok(());
        }
        let entries = fs::read_dir(&folder).map_err(|error| unreadable(&folder, &error))?;
        let mut found: Vec<(String, fs::FileType)> = Vec::new();
        for entry in entries.take(MOST_ENTRIES) {
            let entry = entry.map_err(|error| unreadable(&folder, &error))?;
            let kind = entry
                .file_type()
                .map_err(|error| unreadable(&folder, &error))?;
            found.push((entry.file_name().to_string_lossy().into_owned(), kind));
        }
        found.sort_by(|left, right| left.0.cmp(&right.0));
        for (name, kind) in found {
            let relative = if sub.is_empty() {
                name.clone()
            } else {
                format!("{sub}/{name}")
            };
            if !source.wants(&relative) {
                continue;
            }
            if kind.is_symlink() {
                self.skip(&relative, "a link, which anima does not follow");
            } else if kind.is_file() {
                self.add(&relative, &folder.join(&name), may_hold_a_secret(&relative))?;
            }
        }
        Ok(())
    }

    fn add(&mut self, relative: &str, path: &Path, secret: bool) -> Result<(), Failure> {
        if secret {
            self.skip(relative, "not read: may hold a secret");
            return Ok(());
        }
        if self.files.len() == MOST_FILES {
            return Err(Failure::Usage {
                message: format!("One import takes at most {MOST_FILES} files: name fewer."),
                hint: None,
            });
        }
        let mut bytes = Vec::new();
        let read = File::open(path)
            .and_then(|file| file.take(MOST_FILE_BYTES + 1).read_to_end(&mut bytes));
        read.map_err(|error| unreadable(path, &error))?;
        if bytes.len() as u64 > MOST_FILE_BYTES {
            self.skip(relative, "larger than 256 KiB");
            return Ok(());
        }
        let Ok(text) = String::from_utf8(bytes) else {
            self.skip(relative, "not text");
            return Ok(());
        };
        self.request_bytes += json_length(relative) + json_length(&text);
        if self.request_bytes > MOST_REQUEST_BYTES {
            return Err(Failure::Usage {
                message: "The files are larger than one request to the hub may carry (1 MiB): \
                          name fewer."
                    .to_owned(),
                hint: None,
            });
        }
        self.files.push(SourceFile {
            path: relative.to_owned(),
            text,
        });
        Ok(())
    }
}

/// The length of `text` as a JSON string, with its quotes and escapes.
fn json_length(text: &str) -> usize {
    serde_json::to_string(text).map_or(usize::MAX / 4, |json| json.len() + 16)
}

#[cfg(test)]
mod tests;
