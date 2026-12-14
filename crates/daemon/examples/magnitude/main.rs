//! Local Linux x64 CUDA pilot. Never registers a server with the hub.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod local {
    use std::ffi::OsString;
    use std::io::Read as _;

    use anima_daemon::model::magnitude::{Budget, Error, Setup};

    fn bytes(value: Option<OsString>, scale: u64) -> Result<u64, Error> {
        value
            .and_then(|s| s.to_str()?.parse::<u64>().ok())
            .and_then(|n| n.checked_mul(scale))
            .ok_or(Error::Usage)
    }

    pub fn setup() -> Result<Setup, Error> {
        let mut args = std::env::args_os().skip(1);
        let archive = args.next().ok_or(Error::Usage)?.into();
        let folder = args.next().ok_or(Error::Usage)?.into();
        let cache = args.next().ok_or(Error::Usage)?.into();
        let budget = Budget::new(
            bytes(args.next(), 1 << 30)?,
            bytes(args.next(), 1 << 30)?,
            bytes(args.next(), 1 << 20)?,
        )?;
        let prompt = match args.next() {
            None => None,
            Some(flag) if flag == "--stdin" && args.next().is_none() => {
                let mut text = String::new();
                std::io::stdin().take(8193).read_to_string(&mut text)?;
                Some(text)
            }
            _ => return Err(Error::Usage),
        };
        Ok(Setup {
            archive,
            folder,
            cache,
            budget,
            prompt,
        })
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[tokio::main]
async fn main() -> std::process::ExitCode {
    let Ok(setup) = local::setup() else {
        eprintln!(
            "usage: magnitude ARCHIVE MODEL_FOLDER PRIVATE_CACHE WEIGHTS_GIB GPU_GIB KV_RESERVE_MIB [--stdin]"
        );
        return std::process::ExitCode::FAILURE;
    };
    match anima_daemon::model::magnitude::run(setup).await {
        Ok(report) => {
            println!("{report}");
            std::process::ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() -> std::process::ExitCode {
    eprintln!("The Magnitude pilot requires Linux x64.");
    std::process::ExitCode::FAILURE
}
