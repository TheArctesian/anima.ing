//! Keep provider credentials separate from the app's hub and builder tokens.
use serde_json::Value;
use zeroize::Zeroizing;
pub(super) enum Resulting {
    Reply(Value),
    Order(Zeroizing<String>),
}

pub(super) async fn prepare(input: &str) -> Result<Resulting, String> {
    let mut data: Value = serde_json::from_str(input).map_err(|_| "Invalid order.")?;
    let Some(scope) = data.as_object_mut().and_then(|o| o.remove("vault")) else {
        return Ok(Resulting::Order(Zeroizing::new(input.to_owned())));
    };
    let service = format!("{}.vultr", crate::keystore::SERVICE);
    let origin = scope
        .as_str()
        .filter(|s| !s.is_empty() && s.len() < 512)
        .ok_or("Missing hub.")?
        .to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let failure = "Cannot access the system credential store.".to_owned();
        let entry = keyring::Entry::new(&service, &origin).map_err(|_| failure.clone())?;
        match data["action"].as_str() {
            Some("save-key") => {
                let token = data["token"]
                    .as_str()
                    .filter(|v| !v.is_empty())
                    .ok_or("Missing API key.")?;
                entry.set_password(token).map_err(|_| failure)?;
            }
            Some("forget-key") => match entry.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => (),
                Err(_) => return Err(failure),
            },
            Some("create" | "destroy" | "status") => {
                data["token"] = Value::String(entry.get_password().map_err(|_| failure)?);
                return Ok(Resulting::Order(Zeroizing::new(data.to_string())));
            }
            _ => return Err("Invalid credential request.".into()),
        }
        Ok(Resulting::Reply(Value::Bool(true)))
    })
    .await
    .map_err(|_| "Credential store unavailable.")?
}

pub(super) async fn run(input: &str) -> Result<Value, String> {
    use super::{Command, Duration, PROGRAM, Stdio, environment, folders, timeout};
    use tokio::io::AsyncWriteExt as _;
    let program = crate::carried::program(PROGRAM).ok_or("Anima Link is missing.")?;
    let folder = folders()
        .map_err(|_| "No application folder.")?
        .device
        .with_file_name("exit-orders");
    let mut child = Command::new(program)
        .env_clear()
        .envs(environment(|key| std::env::var_os(key)))
        .args(["vultr", "-state"])
        .arg(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "Cannot start Anima Link.")?;
    let mut stdin = child.stdin.take().ok_or("Missing input pipe.")?;
    stdin
        .write_all(input.as_bytes())
        .await
        .map_err(|_| "Cannot send order.")?;
    drop(stdin);
    let output = timeout(Duration::from_secs(60), child.wait_with_output())
        .await
        .map_err(|_| "Timed out. Check the order before retrying.")?
        .map_err(|_| "Cannot read provider reply.")?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(message
            .trim()
            .strip_prefix("anima-link: ")
            .unwrap_or("Check the order in Vultr.")
            .to_owned());
    }
    serde_json::from_slice(&output.stdout).map_err(|_| "Invalid provider reply.".to_owned())
}
