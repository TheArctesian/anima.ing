//! A subscription bought with `StoreKit` (mobile plan M5-10). A signed transaction is for the account only, so no `Debug`.

use serde::{Deserialize, Serialize};
use tauri::{Runtime, plugin::PluginHandle};

/// The App Store did not do it: the product is not for sale, or the person or the store stopped it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotSold;

/// The price as the App Store writes it for the person, and what it is for: `month` or `year`.
#[derive(Deserialize)]
pub struct Price {
    pub price: String,
    pub period: String,
}

/// One transaction as Apple signed it.
#[derive(Deserialize)]
pub struct Bought {
    pub id: String,
    pub transaction: String,
}

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Purchase {
    Bought {
        bought: Bought,
    },
    /// A parent or a bank must agree first; the App Store tells the account later.
    Pending,
    Cancelled,
}

#[derive(Deserialize)]
struct List {
    transactions: Vec<Bought>,
}

#[derive(Serialize)]
struct Product<'a> {
    product: &'a str,
}

#[derive(Serialize)]
struct Buy<'a> {
    product: &'a str,
    token: &'a str,
}

#[derive(Serialize)]
struct Finish<'a> {
    id: &'a str,
}

/// The App Store of this device.
pub struct Purchases<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Purchases<R> {
    pub(super) fn new(handle: PluginHandle<R>) -> Self {
        Self(handle)
    }

    /// # Errors
    /// `NotSold` when the App Store does not sell `product` here.
    pub async fn price(&self, product: &str) -> Result<Price, NotSold> {
        self.call("productPrice", Product { product }).await
    }

    /// Shows the payment sheet. `token` ties the purchase to the account.
    ///
    /// # Errors
    /// `NotSold` when nothing was bought and the person did not cancel.
    pub async fn buy(&self, product: &str, token: &str) -> Result<Purchase, NotSold> {
        self.call("buyProduct", Buy { product, token }).await
    }

    /// What was bought and never finished.
    ///
    /// # Errors
    /// `NotSold` when the App Store did not answer.
    pub async fn unfinished(&self, product: &str) -> Result<Vec<Bought>, NotSold> {
        self.call::<List>("unfinishedPurchases", Product { product })
            .await
            .map(|list| list.transactions)
    }

    /// What is paid now, after the App Store was asked again.
    ///
    /// # Errors
    /// `NotSold` when the person cancelled or the App Store did not answer.
    pub async fn restore(&self, product: &str) -> Result<Vec<Bought>, NotSold> {
        self.call::<List>("restorePurchases", Product { product })
            .await
            .map(|list| list.transactions)
    }

    /// Finishes a transaction that the account has taken.
    ///
    /// # Errors
    /// `NotSold` when the App Store did not answer.
    pub async fn finish(&self, id: &str) -> Result<(), NotSold> {
        self.call("finishPurchase", Finish { id }).await
    }

    /// Shows the sheet that changes or cancels a subscription.
    ///
    /// # Errors
    /// `NotSold` when iOS did not show it.
    pub async fn manage(&self) -> Result<(), NotSold> {
        self.call("manageSubscriptions", ()).await
    }

    async fn call<T: serde::de::DeserializeOwned>(
        &self,
        name: &str,
        args: impl Serialize,
    ) -> Result<T, NotSold> {
        self.0
            .run_mobile_plugin_async(name, args)
            .await
            .map_err(|_| NotSold)
    }
}
