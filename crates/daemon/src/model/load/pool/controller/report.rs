//! Only report published placements backed by a live worker.
use super::Placements;
use daemon_core::model_work::memory::pool::Placement;
impl Placements {
    pub(in crate::model::load::pool) fn report(&self) -> Option<Placement> {
        let current = self.current.as_ref()?;
        let session = current.session.as_ref()?;
        if self.trial.is_some() || session.lost() || session.draining() {
            return None;
        }
        let lease = self.peer.as_ref()?.lease()?;
        Some(Placement {
            copy: current.copy,
            measured_tps: current.measured_tps,
            peer: lease.peer,
            local_layers: current.plan.local_layers.try_into().ok()?,
            peer_layers: current.plan.peer_layers.try_into().ok()?,
            remote_bytes: current.plan.remote,
        })
    }
}
