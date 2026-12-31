//! A server for the tests: its network cards, a gate that reads our rules, and a Samba that reads
//! our files by the rules of smb.conf(5). Each step can be the last one before a stop.
mod gate;
mod samba;

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    path::PathBuf,
    rc::Rc,
    time::Duration,
};

use crate::{
    Error, Result,
    host::Host,
    network::{Hardware, Link, links},
    people::Right,
};
use samba::Samba;

#[derive(Clone)]
pub struct World(Rc<Server>);

pub struct Server {
    pub files: PathBuf,
    pub cards: RefCell<Vec<(&'static str, &'static str, u64)>>,
    /// The hardware address of the router that answers at each card.
    pub routers: RefCell<HashMap<&'static str, &'static str>>,
    pub rules: RefCell<Option<String>>,
    samba: RefCell<Option<Samba>>,
    /// The number of the last start. A connection lives as long as its Samba.
    starts: Cell<u32>,
    /// The programs that fail.
    pub broken: RefCell<HashSet<&'static str>>,
    /// The steps before the server stops.
    pub steps: Cell<Option<u32>>,
    pub asked: Cell<u32>,
    /// How many of the next answers are of another router.
    pub wrong: Cell<u32>,
    /// Seconds.
    pub time: Cell<u64>,
    /// Seconds since the rules were loaded.
    pub age: Cell<u32>,
}

/// A computer that asks.
#[derive(Clone, Copy)]
pub struct Caller {
    pub card: &'static str,
    pub address: &'static str,
}

pub const HOME: Caller = Caller {
    card: "eth0",
    address: "192.168.1.20",
};

/// An open connection to a share.
pub struct Connection {
    start: u32,
    caller: Caller,
}

impl std::ops::Deref for World {
    type Target = Server;
    fn deref(&self) -> &Server {
        &self.0
    }
}

impl World {
    pub fn new(files: PathBuf) -> Self {
        Self(Rc::new(Server {
            files,
            cards: RefCell::new(vec![("eth0", "192.168.1.10", 1)]),
            routers: RefCell::new(HashMap::from([("eth0", "aa:aa:aa:aa:aa:01")])),
            rules: RefCell::default(),
            samba: RefCell::default(),
            starts: Cell::default(),
            broken: RefCell::default(),
            steps: Cell::default(),
            asked: Cell::default(),
            wrong: Cell::default(),
            time: Cell::default(),
            age: Cell::default(),
        }))
    }

    /// Systemd ends Samba when the broker stops.
    pub fn end_samba(&self) {
        *self.samba.borrow_mut() = None;
    }

    pub fn has_samba(&self) -> bool {
        self.samba.borrow().is_some()
    }

    fn passes(&self, caller: Caller) -> bool {
        let cards = self.cards.borrow();
        let own = cards.first().map_or("192.168.1.10", |(_, own, _)| own);
        let packet = gate::Packet {
            card: caller.card,
            from: caller.address.parse().unwrap(),
            to: own.parse().unwrap(),
            port: 445,
        };
        let rules = self.rules.borrow();
        // Without a table the packet passes: that is why no Samba may run then.
        rules
            .as_ref()
            .is_none_or(|rules| gate::passes(rules, self.age.get(), &packet))
    }

    pub fn open(
        &self,
        caller: Caller,
        who: (&str, &str),
        share: &str,
    ) -> Option<(Right, Connection)> {
        let samba = self.samba.borrow();
        let samba = samba.as_ref().filter(|_| self.passes(caller))?;
        let right = samba.open(who, share)?;
        let start = self.starts.get();
        Some((right, Connection { start, caller }))
    }

    pub fn is_open(&self, connection: &Connection) -> bool {
        self.has_samba() && self.starts.get() == connection.start && self.passes(connection.caller)
    }

    fn step(&self, program: &'static str) -> Result<()> {
        if let Some(steps) = self.steps.get() {
            assert!(steps > 0, "the server stops here");
            self.steps.set(Some(steps - 1));
        }
        if self.broken.borrow().contains(program) {
            Err(Error::Command(program))
        } else {
            Ok(())
        }
    }
}

impl Host for World {
    fn now(&self) -> Duration {
        Duration::from_secs(self.time.get())
    }

    fn links(&self) -> Result<Vec<Link>> {
        self.step("ip")?;
        let (mut cards, mut ways) = (Vec::new(), Vec::new());
        for (number, (name, address, _)) in self.cards.borrow().iter().enumerate() {
            let router = format!("{}.1", address.rsplit_once('.').unwrap().0);
            cards.push(
                serde_json::json!({"ifindex": number, "ifname": name, "operstate": "UP",
                "addr_info": [{"local": address, "prefixlen": 24}]}),
            );
            ways.push(serde_json::json!({"dst": "default", "gateway": router, "dev": name}));
        }
        let (cards, ways) = (
            serde_json::to_vec(&cards).unwrap(),
            serde_json::to_vec(&ways).unwrap(),
        );
        links(&cards, &ways, |name| {
            let all = self.cards.borrow();
            let (_, _, changes) = all.iter().find(|(card, ..)| *card == name)?;
            Some(Hardware {
                wifi: false,
                changes: *changes,
            })
        })
    }

    fn router(&self, link: &Link) -> Result<Option<String>> {
        self.step("arping")?;
        self.asked.set(self.asked.get() + 1);
        if let Some(left) = self.wrong.get().checked_sub(1) {
            self.wrong.set(left);
            return Ok(Some("cc:cc:cc:cc:cc:01".to_owned()));
        }
        let routers = self.routers.borrow();
        let router = routers.get(link.place.interface.as_str());
        Ok(router.map(|router| (*router).to_owned()))
    }

    fn load_gate(&self, rules: &str) -> Result<()> {
        self.step("nft")?;
        if rules.starts_with("delete ") && !self.has_gate() {
            return Err(Error::Command("nft"));
        }
        *self.rules.borrow_mut() = Some(rules.to_owned());
        self.age.set(0);
        Ok(())
    }

    fn has_gate(&self) -> bool {
        self.rules.borrow().is_some()
    }

    fn start(&self) -> Result<()> {
        self.step("start")?;
        assert!(self.has_gate(), "Samba never starts without the table");
        assert!(
            !self.has_samba(),
            "a start changes nothing in a Samba that runs"
        );
        *self.samba.borrow_mut() = Some(Samba::read(&self.files));
        self.starts.set(self.starts.get() + 1);
        Ok(())
    }

    fn stop(&self) -> Result<()> {
        self.step("stop")?;
        // A fault in Samba writes until the end.
        if self.has_samba() {
            drop(std::fs::write(self.files.join("keys/last"), ""));
        }
        self.end_samba();
        Ok(())
    }

    fn reload(&self) -> Result<()> {
        self.step("reload")?;
        assert!(self.has_samba());
        *self.samba.borrow_mut() = Some(Samba::read(&self.files));
        Ok(())
    }

    fn runs(&self) -> bool {
        self.has_samba()
    }
}
