//! What a person sees. It holds no password and no key.
use serde_json::{Value, json};

use super::Sharing;
use crate::{Result, host::Host, network::Link, plan};

impl<H: Host> Sharing<H> {
    pub(super) fn list(&self) -> Result<Value> {
        let folders = self.folders()?;
        let people: Vec<_> = (self.record.people.iter())
            .map(|person| {
                let known = |id| folders.iter().any(|folder| folder.id == id);
                let grants = person.folders.iter().filter(|grant| known(grant.id));
                let grants: Vec<_> = grants.collect();
                json!({ "id": person.id, "name": person.name, "folders": grants })
            })
            .collect();
        let shown: Vec<_> = (folders.iter())
            .map(|folder| {
                let people = self.record.people.iter();
                let people = people.flat_map(|person| &person.folders);
                json!({
                    "id": folder.id,
                    "name": folder.name,
                    "state": plan::fitness(folder, &folders),
                    "people": people.filter(|grant| grant.id == folder.id).count(),
                })
            })
            .collect();
        let networks = self.host.links()?;
        let networks: Result<Vec<_>> = networks.iter().map(|link| self.show(link)).collect();
        Ok(json!({
            "state": self.state,
            "network": self.record.home,
            "networks": networks?,
            "people": people,
            "folders": shown,
        }))
    }

    fn show(&self, link: &Link) -> Result<Value> {
        let judged = self.judged.as_ref().filter(|(seen, _)| seen == link);
        let router = match judged {
            Some((_, router)) => Some(router.clone()),
            None => self.host.router(link)?,
        };
        let card = &link.place.interface;
        let home = self.record.home.as_ref();
        let is_home = home
            .is_some_and(|home| home.interface == *card && Some(&home.router) == router.as_ref());
        Ok(json!({
            "interface": card,
            "kind": if link.hardware.wifi { "wifi" } else { "cable" },
            "address": link.place.address,
            "routerAddress": link.router,
            "router": router,
            "home": is_home,
        }))
    }
}
