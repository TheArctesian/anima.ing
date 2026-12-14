use super::Error;
use crate::{
    config::{home::Home, origin::Reach},
    hub::{HubClient, TIMEOUT, answer::Answer},
    token_store::{Credential, TokenStore},
};
use daemon_core::wire::{VncOutcome, VncPassword, VncReport};
use std::path::Path;

pub(super) struct Identity {
    client: HubClient,
    credential: Credential,
    device: uuid::Uuid,
}

pub(super) fn identity(home: &Home, socket: &Path) -> Result<Identity, Error> {
    let config = home
        .read_config()
        .map_err(|_| Error::Enrolment)?
        .ok_or(Error::Enrolment)?;
    let credential = TokenStore::open(home)
        .load()
        .map_err(|_| Error::Enrolment)?
        .ok_or(Error::Enrolment)?;
    let intended = match config.hub.reach() {
        Reach::LinkSocket(path) => path == socket,
        Reach::OwnLinkSocket => home.link_socket() == socket,
        Reach::Https(_) => false,
    };
    if !intended || credential.hub != config.hub || credential.expires_at <= chrono::Utc::now() {
        return Err(Error::Enrolment);
    }
    crate::device_key::KeyStore::sign_for(home, config.device);
    let client = HubClient::reaching(config.hub.reach(), &home.link_socket(), TIMEOUT)
        .map_err(|_| Error::Enrolment)?;
    Ok(Identity {
        client,
        credential,
        device: config.device,
    })
}

impl Identity {
    pub(super) async fn publish(&self, password: VncPassword) -> Result<(), Error> {
        let report = VncReport {
            device: self.device,
            request: None,
            outcome: VncOutcome::Set,
            password: Some(password),
        };
        match self
            .client
            .report_vnc(&self.credential.token, &report)
            .await
        {
            Answer::Accepted(()) => Ok(()),
            _ => Err(Error::Publication),
        }
    }
}
