//! The key of a renewal and its promotion when the renewed token is saved (K10 Section 15.7).

use daemon_core::device_key::Proof;
use daemon_core::wire::KeyOffer;

use super::super::Pusher;
use crate::device_key::{SIGNER, Slot};
use crate::report;

impl Pusher {
    /// The `key` of a renewal (K10 Section 15.7): the next key kept from a renewal whose answer
    /// was lost, or a new one, and always a new one for a rotation the hub asked for. None for a
    /// daemon that signs nothing: it renews its token alone.
    pub(in crate::push) fn next_key(&self) -> Option<KeyOffer> {
        let keys = self.device_keys.as_ref()?;
        let hub = keys.store.record().ok()?.hub?;
        SIGNER.current()?;
        let kept = if keys.rotate {
            Ok(None)
        } else {
            keys.store.load(Slot::Next)
        };
        let offered = kept
            .and_then(|kept| kept.map_or_else(|| keys.store.make(Slot::Next), Ok))
            .and_then(|key| {
                key.offer(&Proof::Renew {
                    device: self.device,
                    hub,
                })
            });
        offered.inspect_err(report::device_key_failed).ok()
    }

    /// The renewed token is saved: its next key becomes the key in use, as at the hub on the
    /// first use of the token.
    pub(in crate::push) fn key_renewed(&mut self) {
        let Some(keys) = &mut self.device_keys else {
            return;
        };
        keys.rotate = false;
        if let Err(error) = keys.store.promote() {
            report::device_key_failed(&error);
        }
        keys.sign_with_current(self.device);
    }
}
