//! The 15-second work of the loads (K11 Section 11.1): the use of each copy from its counters, the copies that a
//! router lost, the unload of idle copies (FIT-022), and the return of one displaced pin (FIT-023).

use std::sync::atomic::{AtomicBool, Ordering};

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::memory::OnServer;
use daemon_core::model_work::memory::returns::{Displaced, Now, next};
use daemon_core::model_work::memory::room::{Load, idle};
use daemon_core::model_work::router::Status;
use uuid::Uuid;

use super::steps::{Ask, By};
use super::{At, Loads};

impl Loads {
    /// The copies that their servers no longer hold: a server that is not ready lost its copies (a restart, a
    /// stop, a failure), and a router can unload a copy itself. A copy that the router marks failed crashed
    /// (`load_crash`), so its mark ends; each other pinned copy waits for its return.
    async fn lost(&mut self, at: &At<'_>) {
        let mut lost: Vec<(Uuid, bool)> = Vec::new();
        for copy in self.copies.values() {
            if !matches!(copy.held.state, OnServer::Ready | OnServer::Active) {
                continue;
            }
            let Some(router) = at.routers.get(&copy.server) else {
                lost.push((copy.held.copy, true));
                continue;
            };
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            if let Some(resident) = self.resident.as_mut().filter(|r| r.copy == copy.held.copy) {
                if !resident.healthy(&router.key).await {
                    lost.push((copy.held.copy, false));
                }
                continue;
            }
            let Some(listed) = router.statuses(false).await else {
                continue;
            };
            match listed.iter().find(|(id, _)| *id == copy.held.copy) {
                Some((_, Status::Loaded)) => {}
                Some((_, Status::Failed)) => lost.push((copy.held.copy, false)),
                _ => lost.push((copy.held.copy, true)),
            }
        }
        for (copy, displaced) in lost {
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            self.runner_ended(copy, true);
            self.drop_copy(copy, displaced, at.now);
            if !displaced {
                self.end_mark(copy);
            }
        }
    }

    /// Reads the counters of each copy: a request in progress makes a copy `active`, and a request that ended
    /// since the last read makes it used now. The steps of a `model_load` call it too, so that a copy with a
    /// request in progress is not taken for room.
    pub(super) async fn observe(&mut self, at: &At<'_>) {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        self.inspect_resident(at).await;
        self.lost(at).await;
        for copy in self.copies.values_mut() {
            if !matches!(copy.held.state, OnServer::Ready | OnServer::Active) {
                continue;
            }
            let Some(router) = at.routers.get(&copy.server) else {
                continue;
            };
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            let native = self
                .resident
                .as_ref()
                .filter(|r| r.copy == copy.held.copy)
                .map(crate::model::magnitude::Resident::usage);
            #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
            let native = None;
            let Some(used) = (match native {
                Some(used) => Some(used),
                None => router.usage(copy.held.copy).await,
            }) else {
                continue;
            };
            let busy = used.in_progress > 0;
            if busy || used.decodes != copy.decodes || copy.held.state == OnServer::Active {
                copy.held.used_at = at.now;
            }
            if used.decodes != copy.decodes {
                copy.held.returned_unused = false;
            }
            copy.decodes = used.decodes;
            let load = if busy {
                OnServer::Active
            } else {
                OnServer::Ready
            };
            copy.held.state = load;
            if let Some(publication) = &self.publication {
                publication.load((copy.server, &router.key), copy.held.copy, load);
            }
        }
    }

    /// One tick: the use, the idle unloads, then at most one return. An unload that the router does not confirm
    /// is tried again at the next tick.
    pub async fn tick(&mut self, at: &At<'_>, permitted: bool, stop: &AtomicBool) {
        let started = std::time::Instant::now();
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        self.recover(at, permitted, stop).await;
        self.observe(at).await;
        let pending: Vec<Uuid> = self
            .copies
            .values()
            .filter(|copy| copy.held.state == OnServer::Unloading)
            .map(|copy| copy.held.copy)
            .collect();
        for copy in pending {
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            if self.trials.draining(copy) {
                continue;
            }
            if stop.load(Ordering::SeqCst) {
                return;
            }
            self.clear_failed_load(at, copy, false).await;
        }
        for copy in idle(&self.held(), at.now) {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            let _ = self.unload_one(at, copy, false).await;
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        if self.resident.is_some() {
            return;
        }
        if self.lending.load(Ordering::Acquire) {
            return;
        }
        let waiting = self.waiting(at);
        let held = self.held();
        let node = Now {
            usable: at.usable,
            held: &held,
            busy_at: &self.busy_at,
            permitted: permitted && started.elapsed() < std::time::Duration::from_secs(15),
        };
        let Some(copy) = next(&node, &waiting, at.now) else {
            return;
        };
        self.give_back(at, copy, stop).await;
    }

    /// The load of a return: the settings of its last load; a copy that a return loads is takeable at once. A
    /// return that crashes ends the mark (Section 6: the daemon does not load a `load_crash` copy by itself); one
    /// that fails otherwise waits a longer interval; one that gave way to an order waits for the next tick.
    async fn give_back(&mut self, at: &At<'_>, copy: Uuid, stop: &AtomicBool) {
        let Some(kept) = self.kept.get(&copy).cloned() else {
            return;
        };
        let (Some(settings), Some(server)) = (kept.load_settings(), kept.server) else {
            self.end_mark(copy);
            return;
        };
        let ask = Ask {
            server,
            copy,
            settings: &settings,
            reserve_bytes: kept.reserve_bytes,
            keep: Some(kept.keep),
            voice: false,
        };
        let Ok(mut on_node) = self.on_node(&ask, kept.keep, at) else {
            // A check of a load fails: the mark ends (Section 11.1).
            self.end_mark(copy);
            return;
        };
        on_node.held.returned_unused = true;
        let parts = on_node.held.parts.clone();
        let done = self.load_one(at, on_node, &By::Return(stop)).await;
        match done {
            Ok(()) => {
                if let Some(kept) = self.kept.get_mut(&copy) {
                    kept.displaced = false;
                    kept.returned_at = Some(at.now);
                }
                let _ = self.save(copy);
            }
            Err(Cause::LoadCrash) => self.end_mark(copy),
            Err(_) if stop.load(Ordering::SeqCst) => {}
            Err(_) => {
                if let Some(kept) = self.kept.get_mut(&copy) {
                    let mark =
                        Displaced::new(copy, Load { parts }, Some((at.now, kept.interval)), at.now);
                    kept.returned_at = Some(at.now);
                    kept.interval = mark.interval;
                }
                let _ = self.save(copy);
            }
        }
    }

    /// The displaced pins whose server is ready; a pin whose checks of a load fail ends its mark.
    fn waiting(&mut self, at: &At<'_>) -> Vec<Displaced> {
        let mut waiting = Vec::new();
        let mut failed = Vec::new();
        for (copy, kept) in &self.kept {
            // Voice control loads its own copy again.
            if !kept.displaced
                || !kept.keep.pinned
                || self.copies.contains_key(copy)
                || self.is_voice(*copy)
            {
                continue;
            }
            let Some(server) = kept.server.filter(|server| at.routers.contains_key(server)) else {
                continue;
            };
            let Some(settings) = kept.load_settings() else {
                failed.push(*copy);
                continue;
            };
            let ask = Ask {
                server,
                copy: *copy,
                settings: &settings,
                reserve_bytes: kept.reserve_bytes,
                keep: Some(kept.keep),
                voice: false,
            };
            match self.on_node(&ask, kept.keep, at) {
                Ok(on_node) => waiting.push(Displaced {
                    copy: *copy,
                    load: Load {
                        parts: on_node.held.parts,
                    },
                    returned_at: kept.returned_at,
                    interval: kept.interval,
                }),
                Err(_) => failed.push(*copy),
            }
        }
        for copy in failed {
            self.end_mark(copy);
        }
        waiting
    }
}

impl super::Shared {
    // No periodic policy traffic on an idle computer.
    pub(crate) fn needs_permit(&self) -> bool {
        self.loads.try_lock().is_ok_and(|loads| {
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            if loads.trials.due(loads.can_sample())
                || loads
                    .copies
                    .keys()
                    .any(|copy| loads.pool.layers(*copy).is_some_and(|(_, n, _)| n > 0))
            {
                return true;
            }
            loads.kept.values().any(|k| k.displaced && k.keep.pinned)
        })
    }

    /// A permission is consumed by this tick only. A missing permission
    /// permits cleanup but never automatic return or recovery.
    pub(crate) async fn authorized_tick(
        &self,
        servers: &super::supervise::Shared,
        share: Option<u8>,
        revoked: impl Future<Output = ()>,
    ) {
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        drop(revoked);
        let start = std::time::Instant::now();
        let routers = super::routers(servers).await;
        let Ok(mut loads) = self.loads.try_lock() else {
            return;
        };
        let budget = share.map_or(loads.policy_share, |s| s.min(loads.policy_share));
        let memory = loads.budget(budget).await;
        let allowed = share.is_some() && start.elapsed() < std::time::Duration::from_secs(30);
        loads
            .tick(&super::at(&routers, &memory), allowed, &self.waiting)
            .await;
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        if allowed
            && start.elapsed() < std::time::Duration::from_secs(30)
            && share == Some(loads.policy_share)
        {
            loads
                .qualify_idle(&super::at(&routers, &memory), &self.waiting, revoked)
                .await;
        }
    }
}
