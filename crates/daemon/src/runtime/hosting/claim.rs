//! What the applications program adds to a claim (K10 Sections 4 and 7).
use daemon_core::wire::{
    Claim, DaemonToken, Free, PublicPort, Switch, WorkArchitecture, WorkKind, WorkOs, WorkType,
};
use serde_json::Value;

use super::Hosting;
use crate::hub::{HubClient, answer::Answer};

#[cfg(target_os = "linux")]
const OS: WorkOs = WorkOs::Linux;

#[cfg(target_os = "macos")]
const OS: WorkOs = WorkOs::Macos;

/// What the applications program answered for one claim.
#[derive(Default)]
pub(in crate::runtime) struct Offered {
    supported: Vec<WorkType>,
    /// `Some` only when this daemon has a current pair with the applications program: the claim
    /// then carries the consent at the machine, an empty list included.
    public: Option<Vec<PublicPort>>,
    /// The setting "Graphics processors", or none when the program does not answer it.
    graphics: Option<Switch>,
}

impl Offered {
    pub(in crate::runtime) async fn by(hosting: Option<&Hosting>) -> Self {
        let Some(hosting) = hosting else {
            return Self::default();
        };
        let (supported, public, graphics) = tokio::join!(
            hosting.available(),
            hosting.public_ports(),
            hosting.graphics_processors()
        );
        Self {
            supported,
            public: Some(public),
            graphics,
        }
    }

    /// While paired, the claim goes at each poll with `publicPorts`, so a withdrawal reaches the
    /// hub at the next poll (K10 Section 4, R-827).
    #[cfg(target_os = "linux")]
    pub(in crate::runtime) fn needs_claim(&self) -> bool {
        !self.supported.is_empty() || self.public.is_some()
    }

    /// Adds what the program offers, its answers and, when it is due, the adopted list.
    pub(in crate::runtime) async fn add_to(
        &mut self,
        claim: &mut Claim,
        hosting: Option<&mut Hosting>,
    ) {
        claim.public_ports = self.public.take();
        if !self.supported.is_empty() {
            // Only beside `applications` `on`: the hub reads the member of any other claim as off.
            claim.graphics_processors = self.graphics;
            claim.applications = Switch::On;
            claim.types.extend(&self.supported);
            claim.kinds.push(WorkKind::Host);
        }
        let Some(hosting) = hosting else { return };
        if self.supported.is_empty() {
            hosting.adopted_off();
        } else {
            claim.adopted = hosting.adopted_due().await;
        }
    }

    /// Sends the claim, and notes for `hosting` what the hub answered to the adopted list.
    pub(in crate::runtime) async fn submit(
        &self,
        (hub, token): (&HubClient, &DaemonToken),
        claim: &mut Claim,
        hosting: Option<&mut Hosting>,
    ) -> Answer<Option<Value>> {
        let configuration = self
            .supported
            .iter()
            .any(|kind| matches!(kind, WorkType::ApplicationApply | WorkType::ApplicationBack));
        let answer = hub
            .claim_work_with_configuration(token, claim, configuration)
            .await;
        if let (Some(hosting), Some(list)) = (hosting, claim.adopted.take()) {
            hosting.adopted_answered(list, &answer);
        }
        answer
    }

    /// Whether `item` is container work of a type that this claim offered.
    pub(in crate::runtime) fn covers(&self, item: &Value) -> bool {
        item["kind"] == "host"
            && item["type"]
                .as_str()
                .and_then(WorkType::parse)
                .is_some_and(|kind| self.supported.contains(&kind))
    }
}

/// A claim that asks for nothing; `None` on an architecture that K10 does not name.
pub(in crate::runtime) fn empty(device: uuid::Uuid) -> Option<Claim> {
    let architecture = match std::env::consts::ARCH {
        "x86_64" => WorkArchitecture::X86_64,
        "aarch64" => WorkArchitecture::Aarch64,
        _ => return None,
    };
    Some(Claim {
        build_recipes: None,
        device,
        switch: Switch::Off,
        applications: Switch::Off,
        types: Vec::new(),
        kinds: Vec::new(),
        os: OS,
        architecture,
        free: Free {
            slots: 0,
            memory_bytes: 0,
            disk_bytes: 0,
        },
        holds: Vec::new(),
        unclean: false,
        public_ports: None,
        graphics_processors: None,
        adopted: None,
        model_formats: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn body(supported: Vec<WorkType>, graphics: Option<Switch>) -> Value {
        let mut claim = empty(uuid::Uuid::now_v7()).expect("a known architecture");
        let mut offered = Offered {
            supported,
            public: Some(Vec::new()),
            graphics,
        };
        offered.add_to(&mut claim, None).await;
        serde_json::to_value(&claim).expect("a claim body")
    }

    #[tokio::test]
    async fn k10_4_the_claim_carries_graphics_processors_only_as_the_program_answered() {
        for (graphics, member) in [
            (Some(Switch::On), Some("on")),
            (Some(Switch::Off), Some("off")),
            (None, None),
        ] {
            let body = body(vec![WorkType::ApplicationApply], graphics).await;
            assert_eq!(
                body.get("graphicsProcessors").and_then(Value::as_str),
                member
            );
            assert_eq!(body["applications"], "on");
        }
    }

    #[tokio::test]
    async fn k10_4_a_claim_with_applications_off_carries_no_graphics_processors() {
        let body = body(Vec::new(), Some(Switch::On)).await;
        assert_ne!(body.get("applications").and_then(Value::as_str), Some("on"));
        assert!(body.get("graphicsProcessors").is_none(), "{body}");
    }
}
