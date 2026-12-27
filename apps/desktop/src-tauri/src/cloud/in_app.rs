//! The pages of the account inside the app (mobile plan M3-5 and M3-11, MOB-043); only the iPhone app shows them.

use tauri::{State, Webview};

use super::{Cloud, CloudError, from_main};

#[cfg(target_os = "ios")]
const SESSION_LIMIT: std::time::Duration = std::time::Duration::from_secs(600);

/// `true` when the person signed in, `Cancelled` when the person closed the page.
#[tauri::command]
pub async fn cloud_sign_in_session(
    webview: Webview,
    cloud: State<'_, Cloud>,
) -> Result<bool, CloudError> {
    from_main(&webview)?;
    #[cfg(target_os = "ios")]
    return session_sign_in(&webview, &cloud).await;
    #[cfg(not(target_os = "ios"))]
    {
        let _ = cloud;
        Err(CloudError::Unconfigured)
    }
}

/// Shows the page that deletes the account and returns when it is gone (M3-11, R-701). The address is the shell's own.
#[tauri::command]
pub async fn cloud_account_delete_page(webview: Webview) -> Result<(), CloudError> {
    from_main(&webview)?;
    #[cfg(target_os = "ios")]
    return show(&webview, format!("{}/account/delete", super::CLOUD_URL))
        .await
        .map_err(|_| CloudError::Refused)?
        .map_err(|_| CloudError::Refused);
    #[cfg(not(target_os = "ios"))]
    Err(CloudError::Unconfigured)
}

/// The task ends when the page is gone: the person closed it, or it never showed.
#[cfg(target_os = "ios")]
fn show(
    webview: &Webview,
    page: String,
) -> tauri::async_runtime::JoinHandle<Result<(), tauri_plugin_account_session::NotShown>> {
    use tauri::Manager;
    use tauri_plugin_account_session::AccountSession;

    let app = webview.app_handle().clone();
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<AccountSession<tauri::Wry>>().open(&page)
    })
}

/// The code, the verifier and the tokens stay in the shell.
#[cfg(target_os = "ios")]
async fn session_sign_in(webview: &Webview, cloud: &Cloud) -> Result<bool, CloudError> {
    use tauri::Manager;
    use tauri_plugin_account_session::AccountSession;

    use super::{client_id, loopback, pkce, workos};
    use zeroize::Zeroizing;

    let id = client_id()?;
    let mut random = Zeroizing::new([0_u8; 64]);
    getrandom::fill(&mut *random).map_err(|_| CloudError::Refused)?;
    let attempt = pkce::Attempt::from_random(&random);
    let listener = loopback::listen(loopback::PORT).await?;
    let page = attempt
        .page(id, &loopback::address(loopback::PORT))
        .ok_or(CloudError::Refused)?;
    let shown = show(webview, page);
    let code = tokio::select! {
        code = loopback::returned(&listener, &attempt.state) => code,
        // The page went away before the browser came back: the person closed it, or it never showed.
        closed = shown => match closed {
            Ok(Ok(())) => Err(CloudError::Cancelled),
            _ => Err(CloudError::Refused),
        },
        () = tokio::time::sleep(SESSION_LIMIT) => Err(CloudError::Expired),
    };
    let app = webview.app_handle().clone();
    let _ = tauri::async_runtime::spawn_blocking(move || {
        app.state::<AccountSession<tauri::Wry>>().close();
    })
    .await;
    let tokens = workos::exchange(&cloud.http, id, &code?, &attempt.verifier).await?;
    cloud.keep(webview, id, &tokens).await?;
    Ok(true)
}
