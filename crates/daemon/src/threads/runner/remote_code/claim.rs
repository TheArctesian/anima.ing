use crate::{
    hub::{answer::Answer, remote_code::Claimed},
    remote_code::delivery::Delivery,
    threads::wire::remote_code::Enrollment,
};
use daemon_core::wire::{Claim, Free, Switch, WorkArchitecture, WorkOs};

pub(super) fn claimed(
    delivery: &Delivery,
    result: Answer<Claimed>,
) -> Option<(
    Enrollment,
    [u8; 32],
    crate::remote_code::wire::ClaimedLaunch,
)> {
    let Answer::Accepted(Claimed::Work(work)) = result else {
        return None;
    };
    let thread = work["type"] == "agent_thread";
    let claim = serde_json::from_value(work).inspect_err(|_| {
        // `member_unknown`: the error can name a value of the hub, so it is not in the line.
        if thread {
            tracing::warn!("hub start refused: a member or a value that this daemon does not know");
        }
    });
    Some((
        Enrollment::of(delivery.config()),
        delivery.credential_stamp(),
        claim.ok()?,
    ))
}

pub(super) fn claim(device: uuid::Uuid, free: bool) -> Claim {
    Claim {
        applications: Switch::Off,
        build_recipes: None,
        device,
        switch: Switch::Off,
        types: Vec::new(),
        kinds: Vec::new(),
        os: if cfg!(target_os = "macos") {
            WorkOs::Macos
        } else {
            WorkOs::Linux
        },
        architecture: if cfg!(target_arch = "aarch64") {
            WorkArchitecture::Aarch64
        } else {
            WorkArchitecture::X86_64
        },
        free: Free {
            slots: u32::from(free),
            memory_bytes: 0,
            disk_bytes: 0,
        },
        holds: Vec::new(),
        unclean: false,
        public_ports: None,
        graphics_processors: None,
        adopted: None,
        model_formats: Vec::new(),
    }
}

use super::{
    super::{Runner, login},
    Event,
    polling::enrolled,
};
use crate::{
    config::home::Home,
    remote_code::{claim::Advertised, policy::Policy, wire::ClaimedLaunch},
    threads::wire::remote_code::ToHolder,
};
use tokio::time::Instant;
impl Runner {
    pub(super) async fn receive_claim(
        &mut self,
        connection: u64,
        result: Option<(Enrollment, [u8; 32], ClaimedLaunch)>,
        profile: Option<Box<super::profile::Profile>>,
    ) {
        self.remote.claiming = false;
        if connection == self.remote.connection
            && let Some((enrollment, stamp, claim)) = result
            && self.remote.holder == super::Holder::Ready
            && !self.remote.busy()
            && enrolled(self.remote_home()).await.is_some_and(|current| {
                enrollment.matches(current.config()) && current.credential_stamp() == stamp
            })
        {
            if let Some(profile) = profile {
                self.remote
                    .profiles
                    .entry(claim.parameters.launch)
                    .or_insert(*profile);
            }
            self.remote.reserving = true;
            self.remote_send(ToHolder::Reserve { enrollment, claim })
                .await;
        }
    }
    pub(super) fn remote_claim(
        &mut self,
        home: &Home,
        device: uuid::Uuid,
        policy: &crate::remote_code::policy::Policy,
    ) {
        if self.remote.claiming || self.remote.busy() {
            return;
        }
        let switch = if policy.starts_enabled() && self.remote.holder == super::Holder::Ready {
            Switch::On
        } else {
            Switch::Off
        };
        let now = Instant::now();
        if self.remote.due_claim.is_some_and(|due| now < due) && self.remote.threads == Some(switch)
        {
            return;
        }
        let Some(sender) = self.remote.events.clone() else {
            return;
        };
        let home = home.clone();
        let targets = self.remote_targets(policy);
        let base = claim(
            device,
            self.may_start(0).is_ok() && self.remote.holder == super::Holder::Ready,
        );
        let cadence = Advertised::new(&base, Switch::Off, switch, &targets).cadence();
        let connection = self.remote.connection;
        self.remote.claiming = true;
        self.remote.threads = Some(switch);
        self.remote.due_claim = Some(now + cadence);
        tokio::spawn(async move {
            let event = collect(
                home,
                Advertised::new(&base, Switch::Off, switch, &targets),
                connection,
            )
            .await;
            let _ = sender.send(event).await;
        });
    }
    pub(super) fn remote_home(&self) -> Home {
        Home::at(self.dir.parent().unwrap_or(&self.dir).to_owned())
    }

    pub(super) fn remote_policy(&self, home: &Home) -> Option<Policy> {
        let user = crate::readers::agent_sessions::user_home(|name| {
            self.env
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        })?;
        Some(Policy::read(home, user))
    }

    pub(super) fn remote_targets(
        &self,
        policy: &Policy,
    ) -> Vec<crate::remote_code::policy::Target> {
        policy
            .configured_targets()
            .into_iter()
            .filter(|target| {
                login::find(target.program, &self.env, login::executable, login::trusted).is_some()
            })
            .collect()
    }
}

async fn collect(home: Home, mut advert: Advertised<'_>, connection: u64) -> Event {
    let result = if let Some(delivery) = enrolled(home.clone()).await {
        advert.discover(&home, delivery.config()).await;
        let reply = delivery.claim(&advert).await;
        if let Answer::Accepted(crate::hub::remote_code::Claimed::Work(body)) = &reply
            && let Some(id) = body
                .get("installReviewedTool")
                .and_then(serde_json::Value::as_str)
            && enrolled(home.clone())
                .await
                .is_some_and(|active| active.credential_stamp() == delivery.credential_stamp())
        {
            crate::provider_install::install_reviewed(&home, id, delivery.config()).await;
        }
        claimed(&delivery, reply)
    } else {
        None
    };
    let profile = if let Some((_, stamp, claim)) = &result {
        super::profile::Profile::obtain(home, claim, *stamp)
            .await
            .map(Box::new)
    } else {
        None
    };
    Event::Claim {
        connection,
        result,
        profile,
    }
}
