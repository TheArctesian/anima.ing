#[cfg(target_os = "macos")]
use tauri::{LogicalSize, Manager, Webview};
use tauri::{PhysicalPosition, PhysicalSize, Url};

#[cfg(target_os = "macos")]
use crate::web_view::{Tabs, address::may_navigate, tabs::TabId};
use crate::web_view::{
    WebViewError,
    tabs::{Generation, Tab},
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Bounds {
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale_bits: u64,
}

#[cfg(target_os = "macos")]
impl Bounds {
    fn read(view: &Webview) -> Result<Self, WebViewError> {
        let position = view.position().map_err(|_| WebViewError::Native)?;
        let size = view.size().map_err(|_| WebViewError::Native)?;
        let scale = view
            .window()
            .scale_factor()
            .map_err(|_| WebViewError::Native)?;
        if !scale.is_finite() || scale <= 0.0 {
            return Err(WebViewError::Bounds);
        }
        Ok(Self {
            position,
            size,
            scale_bits: scale.to_bits(),
        })
    }
}

/// Identity and geometry for one in-flight sample of an embedded local page.
pub(super) struct Evidence {
    reservation: (Generation, Tab),
    url: Url,
    bounds: Bounds,
}

#[cfg(target_os = "macos")]
impl Evidence {
    pub(super) fn begin(caller: &Webview, id: &TabId) -> Result<(Webview, Self), WebViewError> {
        let app = caller.app_handle();
        let reservation = app.state::<Tabs>().reservation(id)?;
        if !reservation.1.local_preview || reservation.1.popped_out {
            return Err(WebViewError::Arguments);
        }
        let view = app
            .get_webview(&id.view_label())
            .ok_or(WebViewError::UnknownTab)?;
        let url = view.url().map_err(|_| WebViewError::Native)?;
        if !may_navigate(&url, false, Some(&reservation.1.url.as_url().origin())) {
            return Err(WebViewError::Arguments);
        }
        let bounds = Bounds::read(&view)?;
        Ok((
            view,
            Self {
                reservation,
                url,
                bounds,
            },
        ))
    }

    pub(super) fn url(&self) -> &Url {
        &self.url
    }

    pub(super) fn viewport(&self, max_side: u32) -> Result<LogicalSize<u32>, WebViewError> {
        let size = self.bounds.size;
        if !(1..=max_side).contains(&size.width) || !(1..=max_side).contains(&size.height) {
            return Err(WebViewError::Bounds);
        }
        let logical = size.to_logical(f64::from_bits(self.bounds.scale_bits));
        if logical.width == 0 || logical.height == 0 {
            return Err(WebViewError::Bounds);
        }
        Ok(logical)
    }

    pub(super) fn current(&self, view: &Webview, id: &TabId) -> Result<(), WebViewError> {
        let url = view.url().map_err(|_| WebViewError::Native)?;
        let bounds = Bounds::read(view)?;
        let reservation = view.app_handle().state::<Tabs>().reservation(id)?;
        self.check(&reservation, &url, bounds)
    }
}

impl Evidence {
    fn check(
        &self,
        reservation: &(Generation, Tab),
        url: &Url,
        bounds: Bounds,
    ) -> Result<(), WebViewError> {
        if reservation == &self.reservation && url == &self.url && bounds == self.bounds {
            Ok(())
        } else {
            Err(WebViewError::UnknownTab)
        }
    }
}

#[cfg(test)]
mod tests;
