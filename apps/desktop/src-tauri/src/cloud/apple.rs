//! Solo bought through Apple in the iPhone and iPad app (mobile plan M5-10, `contracts/apple-subscription.md`).
//! The signed transaction goes from `StoreKit` to the account inside the shell; the web view gets states and a price.

use serde::Serialize;
use tauri::{State, Webview};

use super::{Cloud, CloudError, from_main};

/// What Settings shows.
#[derive(Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
#[cfg_attr(
    not(target_os = "ios"),
    expect(dead_code, reason = "only the App Store sells")
)]
pub enum Shown {
    Off,
    Card,
    /// The price is the App Store's own text, in the currency of the person.
    Offer {
        price: String,
        period: String,
    },
    Apple {
        until: Option<String>,
        renews: bool,
        failed: bool,
    },
}

/// How a purchase or a restore ended.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(
    not(target_os = "ios"),
    expect(dead_code, reason = "only the App Store sells")
)]
pub enum Ended {
    Solo,
    Lapsed,
    OtherAccount,
    Waiting,
    Card,
    /// The App Store waits for somebody else to agree.
    Pending,
    /// A restore found nothing.
    Nothing,
}

#[tauri::command]
pub async fn cloud_apple_solo(
    webview: Webview,
    cloud: State<'_, Cloud>,
) -> Result<Shown, CloudError> {
    from_main(&webview)?;
    #[cfg(target_os = "ios")]
    return store::shown(&webview, &cloud).await;
    #[cfg(not(target_os = "ios"))]
    unsold(&cloud)
}

#[tauri::command]
pub async fn cloud_apple_subscribe(
    webview: Webview,
    cloud: State<'_, Cloud>,
) -> Result<Ended, CloudError> {
    from_main(&webview)?;
    #[cfg(target_os = "ios")]
    return store::subscribe(&webview, &cloud).await;
    #[cfg(not(target_os = "ios"))]
    unsold(&cloud)
}

#[tauri::command]
pub async fn cloud_apple_restore(
    webview: Webview,
    cloud: State<'_, Cloud>,
) -> Result<Ended, CloudError> {
    from_main(&webview)?;
    #[cfg(target_os = "ios")]
    return store::restore(&webview, &cloud).await;
    #[cfg(not(target_os = "ios"))]
    unsold(&cloud)
}

/// Shows the sheet of iOS that cancels a subscription and returns when it is gone.
#[tauri::command]
pub async fn cloud_apple_manage(webview: Webview) -> Result<(), CloudError> {
    from_main(&webview)?;
    #[cfg(target_os = "ios")]
    return store::manage(&webview).await;
    #[cfg(not(target_os = "ios"))]
    Err(CloudError::Unconfigured)
}

#[cfg(not(target_os = "ios"))]
fn unsold<T>(_: &Cloud) -> Result<T, CloudError> {
    Err(CloudError::Unconfigured)
}

#[cfg(target_os = "ios")]
mod store {
    use tauri::{Manager, Webview, Wry};
    use tauri_plugin_account_session::{Bought, NotSold, Purchase, Purchases};

    use super::super::{CLOUD_URL, Cloud, CloudError, api::apple};
    use super::{Ended, Shown};

    impl From<apple::Taken> for Ended {
        fn from(taken: apple::Taken) -> Self {
            match taken {
                apple::Taken::Solo => Self::Solo,
                apple::Taken::Lapsed => Self::Lapsed,
                apple::Taken::OtherAccount => Self::OtherAccount,
                apple::Taken::Waiting => Self::Waiting,
                apple::Taken::Card => Self::Card,
            }
        }
    }

    fn failed(_: NotSold) -> CloudError {
        CloudError::Refused
    }

    async fn asked(webview: &Webview, cloud: &Cloud) -> Result<apple::Answer, CloudError> {
        let http = cloud.http.clone();
        cloud
            .with_access(webview, |token| {
                let http = http.clone();
                async move { apple::solo(&http, CLOUD_URL, &token).await }
            })
            .await
    }

    /// Gives what Apple signed to the account, and finishes it when the account will not need it again.
    async fn hand_over(
        webview: &Webview,
        cloud: &Cloud,
        bought: &Bought,
    ) -> Result<Ended, CloudError> {
        let http = cloud.http.clone();
        let taken = cloud
            .with_access(webview, |token| {
                let (http, signed) = (http.clone(), bought.transaction.clone());
                async move { apple::purchase(&http, CLOUD_URL, &token, &signed).await }
            })
            .await?;
        if taken.is_final() {
            // One that is not finished now is handed over again the next time, which changes nothing.
            let _ = webview.state::<Purchases<Wry>>().finish(&bought.id).await;
        }
        Ok(taken.into())
    }

    pub(super) async fn shown(webview: &Webview, cloud: &Cloud) -> Result<Shown, CloudError> {
        let store = webview.state::<Purchases<Wry>>();
        let mut answer = asked(webview, cloud).await?;
        if let apple::Answer::Offer { product, .. } = &answer {
            // Bought before, and the app closed or the network failed before the account had it.
            let waiting = store.unfinished(product).await.unwrap_or_default();
            for bought in &waiting {
                let _ = hand_over(webview, cloud, bought).await;
            }
            if !waiting.is_empty() {
                answer = asked(webview, cloud).await?;
            }
        }
        Ok(match answer {
            apple::Answer::Off => Shown::Off,
            apple::Answer::Card => Shown::Card,
            apple::Answer::Apple {
                until,
                renews,
                failed,
            } => Shown::Apple {
                until,
                renews,
                failed,
            },
            apple::Answer::Offer { product, .. } => match store.price(&product).await {
                Ok(price) => Shown::Offer {
                    price: price.price,
                    period: price.period,
                },
                Err(NotSold) => Shown::Off,
            },
        })
    }

    pub(super) async fn subscribe(webview: &Webview, cloud: &Cloud) -> Result<Ended, CloudError> {
        // Asked again, so that an account that paid on the site a moment ago does not pay twice.
        let (product, token) = match asked(webview, cloud).await? {
            apple::Answer::Offer { product, token } => (product, token),
            apple::Answer::Card => return Ok(Ended::Card),
            apple::Answer::Apple { .. } => return Ok(Ended::Solo),
            apple::Answer::Off => return Err(CloudError::Refused),
        };
        let store = webview.state::<Purchases<Wry>>();
        match store.buy(&product, &token).await.map_err(failed)? {
            Purchase::Pending => Ok(Ended::Pending),
            Purchase::Cancelled => Err(CloudError::Cancelled),
            // It is paid from here: a failure is not one of the purchase, and `shown` hands it over again.
            Purchase::Bought { bought } => Ok(hand_over(webview, cloud, &bought)
                .await
                .unwrap_or(Ended::Waiting)),
        }
    }

    pub(super) async fn restore(webview: &Webview, cloud: &Cloud) -> Result<Ended, CloudError> {
        let apple::Answer::Offer { product, .. } = asked(webview, cloud).await? else {
            return Ok(Ended::Nothing);
        };
        let store = webview.state::<Purchases<Wry>>();
        let mut ended = Ended::Nothing;
        for bought in store.restore(&product).await.map_err(failed)? {
            ended = hand_over(webview, cloud, &bought).await?;
        }
        Ok(ended)
    }

    pub(super) async fn manage(webview: &Webview) -> Result<(), CloudError> {
        webview
            .state::<Purchases<Wry>>()
            .manage()
            .await
            .map_err(failed)
    }
}
