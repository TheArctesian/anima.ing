//! The pusher's part of the key of the device (K10 Sections 15.4 and 15.7, K8 Section 12): the
//! signer of the process, the key that a daemon with none gives to the hub, and the next key of
//! each renewal.

use daemon_core::device_key::Proof;
use daemon_core::wire::{DeviceKeyRequest, KeyOffer};
use uuid::Uuid;

use super::Pusher;
use crate::device_key::{DeviceKey, KeyError, KeyRecord, KeyStore, SIGNER, Signing, Slot};
use crate::hub::answer::Answer;
use crate::report;

/// The key store of the pusher and what it still has to do with it.
pub(super) struct DeviceKeys {
    store: KeyStore,
    /// The hub asked for a new key at once (`rotateKey`).
    rotate: bool,
    /// The key was given to the hub in this run, or cannot be.
    offered: bool,
}

impl DeviceKeys {
    fn open(store: KeyStore, device: Uuid) -> Self {
        let keys = Self {
            store,
            rotate: false,
            offered: false,
        };
        keys.sign_with_current(device);
        keys
    }

    /// The key in use signs the requests of the process; nothing signs when the daemon has no
    /// key or does not know its hub.
    fn sign_with_current(&self, device: Uuid) {
        let signing = self.store.signing(device).unwrap_or_else(|error| {
            report::device_key_failed(&error);
            None
        });
        SIGNER.set(signing);
    }

    /// The key to give: the key in use when the hub has not answered for it yet, else a new one.
    fn to_offer(&self, record: KeyRecord) -> Result<Option<DeviceKey>, KeyError> {
        match self.store.load(Slot::Current)? {
            Some(key) if record.state.is_none() => Ok(Some(key)),
            Some(_) => Ok(None),
            None => self.store.make(Slot::Current).map(Some),
        }
    }
}

impl Pusher {
    /// The same pusher with the key of the device in `store`: it signs each request of the
    /// process, gives the hub a key when the device has none there, and renews with a new key.
    #[must_use]
    pub fn with_device_key(self, store: KeyStore) -> Self {
        let keys = DeviceKeys::open(store, self.device);
        Self {
            device_keys: Some(keys),
            ..self
        }
    }

    /// Takes the flag `rotateKey` of an `Accepted`: the next round renews at once.
    pub(super) fn follow_rotation(&mut self, asked: bool) {
        if let Some(keys) = &mut self.device_keys {
            keys.rotate |= asked;
        }
    }

    pub(super) fn rotation_asked(&self) -> bool {
        self.device_keys.as_ref().is_some_and(|keys| keys.rotate)
    }

    /// Once in a run: a key that the hub has not answered for goes to
    /// `POST /daemon/v1/device-key`. A daemon that does not know the identity of its hub (one
    /// enrolled before task W7) cannot make the proof, and says so.
    pub(super) async fn offer_key_once(&mut self) {
        let Some(keys) = &mut self.device_keys else {
            return;
        };
        if keys.offered {
            return;
        }
        keys.offered = true;
        let record = match keys.store.record() {
            Ok(record) => record,
            Err(error) => return report::device_key_failed(&error),
        };
        let Some(hub) = record.hub else {
            return report::device_key_needs_enrolment();
        };
        let key = match keys.to_offer(record) {
            Ok(Some(key)) => key,
            Ok(None) => return,
            Err(error) => return report::device_key_failed(&error),
        };
        let offer = match key.offer(&Proof::Add {
            device: self.device,
            hub,
        }) {
            Ok(offer) => offer,
            Err(error) => return report::device_key_failed(&error),
        };
        SIGNER.set(Some(Signing::new(key, hub, self.device)));
        let store = keys.store.clone();
        let asked = DeviceKeyRequest {
            device: self.device,
            key: offer,
        };
        match self.hub.offer_key(&self.credential.token, &asked).await {
            Answer::Accepted(answer) => {
                let record = KeyRecord {
                    hub: Some(answer.hub),
                    state: Some(answer.state),
                };
                report::device_key_given(answer.state, &asked.key.public.id());
                if let Err(error) = store.save_record(record) {
                    report::device_key_failed(&error);
                }
            }
            Answer::Refused(code) => report::device_key_refused(code),
            Answer::Failed(cause) => {
                report::device_key_not_given(cause);
                if let Some(keys) = &mut self.device_keys {
                    keys.offered = false;
                }
            }
        }
    }

    /// The `key` of a renewal (K10 Section 15.7): the next key kept from a renewal whose answer
    /// was lost, or a new one, and always a new one for a rotation the hub asked for. None for a
    /// daemon that signs nothing: it renews its token alone.
    pub(super) fn next_key(&self) -> Option<KeyOffer> {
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
    pub(super) fn key_renewed(&mut self) {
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
