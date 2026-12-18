//! Core Location objects stay on the main run loop. One bounded request per observation.
#![expect(
    unsafe_code,
    reason = "Core Location exposes its delegate and one-shot request through Objective-C"
)]

use super::{LocationReport, State, Utc, fresh, observation};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{NSObject, ProtocolObject},
};
use objc2_core_location::{
    CLAuthorizationStatus as Access, CLLocation, CLLocationManager, CLLocationManagerDelegate,
};
use objc2_foundation::{NSArray, NSError, NSObjectProtocol};
use std::{
    cell::{Cell, RefCell},
    time::{Duration, UNIX_EPOCH},
};
use tauri::{Runtime, Webview};
use tokio::sync::oneshot;
use uuid::Uuid;

type Answer = Result<LocationReport, State>;

struct Request {
    reply: RefCell<Option<oneshot::Sender<Answer>>>,
    started: Cell<bool>,
}

define_class!(
    // SAFETY: NSObject subclass with main-thread-only Rust state. All selectors use
    // CLLocationManagerDelegate's signatures, and no borrowed argument escapes.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "AnimaPositionDelegate"]
    #[ivars = Request]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}
    unsafe impl CLLocationManagerDelegate for Delegate {
        #[unsafe(method(locationManagerDidChangeAuthorization:))]
        fn authorized(&self, manager: &CLLocationManager) {
            self.request(manager);
        }

        #[unsafe(method(locationManager:didUpdateLocations:))]
        fn located(&self, manager: &CLLocationManager, locations: &NSArray<CLLocation>) {
            if permitted(manager) {
                self.finish(
                    locations
                        .lastObject()
                        .as_deref()
                        .and_then(read)
                        .ok_or(State::Unavailable),
                );
            } else {
                self.finish(Err(State::Denied));
            }
        }

        #[unsafe(method(locationManager:didFailWithError:))]
        fn failed(&self, manager: &CLLocationManager, _error: &NSError) {
            self.finish(Err(if permitted(manager) {
                State::Unavailable
            } else {
                State::Denied
            }));
        }
    }
);

fn permitted(manager: &CLLocationManager) -> bool {
    // SAFETY: the manager and delegate are alive on the same main run loop.
    matches!(
        unsafe { manager.authorizationStatus() },
        Access::AuthorizedAlways | Access::AuthorizedWhenInUse
    )
}

fn read(location: &CLLocation) -> Option<LocationReport> {
    // SAFETY: immutable properties read while the delegate holds the location.
    let (point, accuracy, seconds) = unsafe {
        (
            location.coordinate(),
            location.horizontalAccuracy(),
            location.timestamp().timeIntervalSince1970(),
        )
    };
    let time = UNIX_EPOCH.checked_add(Duration::try_from_secs_f64(seconds).ok()?)?;
    let report = observation(time.into(), point.latitude, point.longitude, accuracy);
    fresh(&report, Utc::now()).then_some(report)
}

impl Delegate {
    fn finish(&self, outcome: Answer) {
        if let Some(reply) = self.ivars().reply.take()
            && reply.send(outcome).is_err()
        {
            tauri_plugin_log::log::debug!("Location request ended");
        }
    }

    fn request(&self, manager: &CLLocationManager) {
        // SAFETY: delegate is installed, implements both callbacks, and lives until cancellation.
        unsafe {
            if permitted(manager) {
                if !self.ivars().started.replace(true) {
                    manager.requestLocation();
                }
            } else if manager.authorizationStatus() != Access::NotDetermined {
                self.finish(Err(State::Denied));
            }
        }
    }
}

struct Pending {
    id: Uuid,
    manager: Retained<CLLocationManager>,
    _delegate: Retained<Delegate>,
}

thread_local! {
    static PENDING: RefCell<Option<Pending>> = const { RefCell::new(None) };
}

fn begin(id: Uuid, ask: bool, reply: oneshot::Sender<Answer>) {
    if reply.is_closed() {
        return;
    }
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    let delegate = Delegate::alloc(main).set_ivars(Request {
        reply: RefCell::new(Some(reply)),
        started: Cell::new(false),
    });
    // SAFETY: objects are constructed on the main thread and retained together.
    unsafe {
        let delegate: Retained<Delegate> = msg_send![super(delegate), init];
        let manager = CLLocationManager::new();
        manager.setDesiredAccuracy(100.0);
        manager.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        if manager.authorizationStatus() == Access::NotDetermined {
            if ask {
                manager.requestWhenInUseAuthorization();
            } else {
                delegate.finish(Err(State::Denied));
            }
        } else {
            delegate.request(&manager);
        }
        PENDING.set(Some(Pending {
            id,
            manager,
            _delegate: delegate,
        }));
    }
}

struct Cancel<'a, R: Runtime>(&'a Webview<R>, Uuid);

impl<R: Runtime> Drop for Cancel<'_, R> {
    fn drop(&mut self) {
        let id = self.1;
        if self
            .0
            .run_on_main_thread(move || {
                PENDING.with_borrow_mut(|pending| {
                    if let Some(request) = pending.as_ref().filter(|r| r.id == id) {
                        // SAFETY: cancel before releasing the delegate on its own run loop.
                        unsafe { request.manager.stopUpdatingLocation() };
                        *pending = None;
                    }
                });
            })
            .is_err()
        {
            tauri_plugin_log::log::debug!("Location run loop closed");
        }
    }
}

#[derive(Default)]
pub(super) struct Source {}

impl Source {
    pub(super) async fn sample<R: Runtime>(&mut self, view: &Webview<R>, ask: bool) -> Answer {
        let (reply, result) = oneshot::channel();
        let id = Uuid::now_v7();
        view.run_on_main_thread(move || begin(id, ask, reply))
            .map_err(|_| State::Unavailable)?;
        let _cancel = Cancel(view, id);
        result.await.unwrap_or(Err(State::Unavailable))
    }
}
