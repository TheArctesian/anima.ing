//! Admits a computer with no application to the link, and takes it off, for a request of a person
//! or for the hub's own work (HM-T33, CVM-030). No audit entry holds an invite or a claim
//! (LOG-007).

use std::{net::IpAddr, path::PathBuf};

use async_graphql::{Context, Result};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use zeroize::Zeroizing;

use super::{
    super::{
        claims::{CLAIM_BYTES, ClaimHash, ComputerClaims, OpenClaim},
        model::{ListedInvite, Refusal},
    },
    Change, Control, Error, ListedDevice, MadeInvite, Request, Revoked,
    change::{self, Record},
    control_of,
    hosted::CLAIM_LIFE,
    to_graphql,
};
use crate::{
    api_errors::{ErrorCode, coded, internal, schema_dependency},
    fleet::access,
};

const NAME_TWICE: &str = "More than one device of the link has this name. Revoke the one that \
                          is not this computer from the link, then make the install code again.";

/// The link of the hub and who acts on it.
#[derive(Clone)]
pub(crate) struct Desk {
    control: Control,
    claims: ComputerClaims,
    record: Record,
}

/// What a computer needs to join. A secret, so no `Debug`.
pub(crate) struct Admission {
    /// `None` when a computer with the name is on the link already.
    pub invite: Option<Zeroizing<String>>,
    pub claim: Zeroizing<String>,
    pub expires: DateTime<Utc>,
}

impl Admission {
    /// What the hub keeps of the claim, to know the computer that used it.
    pub fn claim_sha256(&self) -> [u8; 32] {
        *ClaimHash::of(&self.claim).bytes()
    }

    /// The one text that `deploy/bin/anima-install` reads.
    pub fn install_code(&self) -> Zeroizing<String> {
        let mut code = Zeroizing::new(format!("anima-install.1.{}", self.claim.as_str()));
        if let Some(invite) = &self.invite {
            code.push('.');
            code.push_str(invite);
        }
        code
    }
}

impl Desk {
    pub fn from_context(ctx: &Context<'_>) -> Result<Self> {
        Ok(Self {
            control: control_of(ctx)?,
            claims: schema_dependency::<ComputerClaims>(ctx)?.clone(),
            record: Record::from_context(ctx)?,
        })
    }

    /// `UNAVAILABLE` for a hub with no link: `socket` is `ANIMA_LINK_CONTROL`.
    pub fn new(socket: Option<PathBuf>, claims: ComputerClaims, record: Record) -> Result<Self> {
        let control = (socket.map(Control::of_hub)).ok_or_else(|| to_graphql(&Error::Off, None))?;
        Ok(Self {
            control,
            claims,
            record,
        })
    }

    /// An invite and a claim for the computer `name`; a new claim ends the open one of the name.
    /// Both end after `minutes`, or after the whole life of an invite.
    pub async fn admit(&self, name: &str, minutes: Option<u32>) -> Result<Admission> {
        let named = self.named(name).await?;
        if named.len() > 1 {
            return Err(coded(NAME_TWICE, ErrorCode::Conflict));
        }
        // An older invite of the name could join a second computer with the same name.
        self.cancel_invites(name).await?;
        let now = self.record.now;
        let end = minutes.map(|minutes| now + TimeDelta::minutes(minutes.into()));
        let (invite, expires) = if named.is_empty() {
            let made = self.invite(name, minutes).await?;
            let invite = Zeroizing::new(made.invite.expose().to_owned());
            (
                Some(invite),
                end.map_or(made.expires, |end| end.min(made.expires)),
            )
        } else {
            (self.record.note(change::install_claim_made(name))).await?;
            (None, end.unwrap_or(now + CLAIM_LIFE))
        };
        let random = access::random_bytes::<CLAIM_BYTES>().map_err(internal)?;
        let claim = Zeroizing::new(URL_SAFE_NO_PAD.encode(random));
        let open = OpenClaim {
            device_name: name.to_owned(),
            expires,
        };
        (self.claims.0).open(ClaimHash::of(&claim), open, now);
        Ok(Admission {
            invite,
            claim,
            expires,
        })
    }

    /// The link addresses of the computers named `name`.
    pub async fn addresses(&self, name: &str) -> Result<Vec<IpAddr>> {
        let named = self.named(name).await?;
        Ok(named.iter().map(|device| device.address).collect())
    }

    /// The names of the computers on the link.
    pub async fn names(&self) -> Result<Vec<String>> {
        let devices: Vec<ListedDevice> = self.asked(Request::DevicesList).await?;
        Ok(devices.into_iter().map(|device| device.name).collect())
    }

    /// Cancels each open invite of the link for `name`, with one audit entry when there was one.
    pub async fn cancel_invites(&self, name: &str) -> Result<()> {
        let open: Vec<ListedInvite> = self.asked(Request::InvitesList).await?;
        let mut cancelled = 0_usize;
        for invite in open.iter().filter(|invite| invite.name == name) {
            (self.asked::<()>(Request::InvitesCancel { id: &invite.id })).await?;
            cancelled += 1;
        }
        if cancelled == 0 {
            return Ok(());
        }
        let entry = change::invites_cancelled(name, cancelled);
        self.record.note(entry).await
    }

    /// Takes the computer at `address` off the link, if it is there (LNK-004).
    pub async fn revoke(&self, address: IpAddr) -> Result<()> {
        let listed: Vec<ListedDevice> = self.asked(Request::DevicesList).await?;
        let Some(device) = listed.into_iter().find(|device| device.address == address) else {
            return Ok(());
        };
        let (control, key) = (self.control.clone(), device.key.clone());
        let revocation = Change {
            call: async move {
                let request = Request::DevicesRevoke { key: &key };
                control.call::<Revoked>(request).await
            },
            field: None,
            entry_of: move |revoked: &Revoked| change::device_revoked(&device, revoked),
            unwritten: |_: Revoked| std::future::ready(change::REVOKED_UNAUDITED),
        };
        change::run_by(self.record.clone(), revocation)
            .await
            .map(drop)
    }

    async fn named(&self, name: &str) -> Result<Vec<ListedDevice>> {
        let mut devices: Vec<ListedDevice> = self.asked(Request::DevicesList).await?;
        devices.retain(|device| device.name == name);
        Ok(devices)
    }

    async fn asked<T: serde::de::DeserializeOwned>(&self, request: Request<'_>) -> Result<T> {
        (self.control.call(request).await).map_err(|error| to_graphql(&error, None))
    }

    /// An invite whose audit entry cannot be written is withdrawn (LOG-005).
    async fn invite(&self, name: &str, minutes: Option<u32>) -> Result<MadeInvite> {
        let (asked, control) = (self.control.clone(), self.control.clone());
        let [name, entry_name, undo_name] = std::array::from_fn(|_| name.to_owned());
        let invitation = Change {
            call: async move {
                let request = |minutes| Request::InvitesMake {
                    name: &name,
                    minutes,
                };
                match asked.call::<MadeInvite>(request(minutes)).await {
                    // A link of an earlier release does not know `minutes`. Its invite lives as
                    // long as each other one, and the claim still ends when it was asked to.
                    Err(Error::Refused(Refusal::BadRequest)) if minutes.is_some() => {
                        asked.call(request(None)).await
                    }
                    made => made,
                }
            },
            field: Some("name"),
            entry_of: move |made: &MadeInvite| change::invite_made(&entry_name, made),
            unwritten: move |made: MadeInvite| async move {
                change::withdrawn(&control, &undo_name, made.expires).await
            },
        };
        change::run_by(self.record.clone(), invitation).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hm_t33_an_install_code_has_the_claim_and_then_the_invite() {
        let mut admission = Admission {
            invite: Some(Zeroizing::new("anima-invite.1.Y29kZQ.hub".to_owned())),
            claim: Zeroizing::new("Q2xhaW0".to_owned()),
            expires: DateTime::UNIX_EPOCH,
        };
        assert_eq!(
            *admission.install_code(),
            "anima-install.1.Q2xhaW0.anima-invite.1.Y29kZQ.hub"
        );
        admission.invite = None;
        assert_eq!(*admission.install_code(), "anima-install.1.Q2xhaW0");
    }
}
