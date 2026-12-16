//! Only report published placements backed by a live worker.
use super::Placements;
use daemon_core::model_work::memory::pool::Placement;
impl Placements {
    // An expired lease must not make a split look like a local completion.
    pub(in crate::model::load) fn layers(
        &self,
        copy: uuid::Uuid,
    ) -> Option<(usize, usize, Option<uuid::Uuid>)> {
        let p = self.current.as_ref().filter(|p| p.copy == copy)?;
        Some((
            p.plan.local_layers,
            p.plan.peer_layers,
            p.session.as_ref().map(|s| s.peer),
        ))
    }

    pub(in crate::model::load::pool) fn report(&self) -> Option<Placement> {
        let current = self.current.as_ref()?;
        let session = current.session.as_ref()?;
        if self.trial.is_some() || session.lost() || session.draining() {
            return None;
        }
        let lease = self.peer.as_ref()?.lease()?;
        if session.peer != lease.peer {
            return None;
        }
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
