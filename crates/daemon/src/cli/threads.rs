use super::{CliError, Command, PathBuf, work};

/// `threads` alone starts the runner; `here` and `folders` set what the hub may start (TH33).
pub(super) fn parse(mut args: impl Iterator<Item = String>) -> Result<Command, CliError> {
    match args.next().as_deref() {
        None => Ok(Command::Threads),
        Some("tools") => match (args.next(), args.next()) {
            (Some(value), None) => Ok(Command::ProviderTools(value)),
            _ => Err(CliError::Usage),
        },
        Some("share-models") => work(args).map(Command::ShareModels),
        Some("here") => work(args).map(|on| Command::ThreadsHere { on }),
        Some("folders") => Ok(Command::ThreadsFolders(args.map(PathBuf::from).collect())),
        Some(_) => Err(CliError::Usage),
    }
}
