//! Claim advertisement adds whole project/folder/program pairs to the existing K10 claim.

use daemon_core::wire::{Claim, Free, Held, Switch, WorkArchitecture, WorkOs};
use serde::Serialize;
use uuid::Uuid;

use super::policy::Target;

const LIMIT: usize = 8 * 1024;

pub struct Advertised<'a> {
    base: &'a Claim,
    threads: Switch,
    applications: Switch,
    types: Vec<&'static str>,
    kinds: Vec<&'static str>,
    thread_targets: Vec<&'a Target>,
    thread_models: Vec<String>,
    missing_tools: Vec<String>,
}

// Flattening an unchanged existing Claim would duplicate the lists. Include its
// fields explicitly on the wire, retaining the existing meanings of each switch.
impl<'a> Advertised<'a> {
    #[must_use]
    pub fn new(
        base: &'a Claim,
        applications: Switch,
        threads: Switch,
        pairs: &'a [Target],
    ) -> Self {
        let mut types = base
            .types
            .iter()
            .map(|kind| kind.as_str())
            .collect::<Vec<_>>();
        let mut kinds = base
            .kinds
            .iter()
            .map(|kind| match kind {
                daemon_core::wire::WorkKind::Container => "container",
                daemon_core::wire::WorkKind::Native => "native",
                daemon_core::wire::WorkKind::Model => "model",
                daemon_core::wire::WorkKind::Host => "host",
                daemon_core::wire::WorkKind::Unknown => "unknown",
            })
            .collect::<Vec<_>>();
        if threads == Switch::On {
            types.push("agent_thread");
            kinds.push("person");
        }
        let mut claim = Self {
            base,
            applications,
            threads,
            types,
            kinds,
            thread_targets: Vec::new(),
            thread_models: Vec::new(),
            missing_tools: Vec::new(),
        };
        if threads == Switch::On {
            claim.pack(pairs);
        }
        claim
    }

    #[must_use]
    pub const fn device(&self) -> Uuid {
        self.base.device
    }

    #[must_use]
    pub const fn cadence(&self) -> std::time::Duration {
        if matches!(self.threads, Switch::On)
            || matches!(self.applications, Switch::On)
            || matches!(self.base.switch, Switch::On)
        {
            std::time::Duration::from_secs(10)
        } else {
            std::time::Duration::from_secs(3600)
        }
    }

    fn pack(&mut self, pairs: &'a [Target]) {
        for target in pairs {
            if self.thread_targets.contains(&target) {
                continue;
            }
            self.thread_targets.push(target);
            if self.encode().is_none() {
                self.thread_targets.pop();
            }
        }
    }

    #[cfg(unix)]
    pub(crate) async fn discover(
        &mut self,
        home: &crate::config::home::Home,
        config: &crate::config::Config,
    ) {
        if self.threads == Switch::On && self.device() == config.device {
            self.missing_tools = crate::provider_install::missing(home);
            if self.encode().is_none() {
                self.missing_tools.clear();
            }
        }
        if self.thread_targets.is_empty()
            || self.device() != config.device
            || !super::start_here::shares_models(home, config)
        {
            return;
        }
        let rows = anima_cli::model_address::agent::direct::inventory().await;
        if super::start_here::shares_models(home, config) {
            self.pack_models(&rows);
        }
    }

    #[cfg(unix)]
    fn pack_models(&mut self, rows: &[serde_json::Value]) {
        for id in rows.iter().filter_map(|row| row["id"].as_str()) {
            if !super::wire::valid_local_model(id)
                || self.thread_models.iter().any(|other| other == id)
            {
                continue;
            }
            self.thread_models.push(id.to_owned());
            if self.encode().is_none() {
                self.thread_models.pop();
            }
            if self.thread_models.len() == 128 {
                break;
            }
        }
    }

    pub(crate) fn encode(&self) -> Option<zeroize::Zeroizing<Vec<u8>>> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct ClaimWire<'a> {
            device: Uuid,
            switch: Switch,
            applications: Switch,
            threads: Switch,
            types: &'a [&'static str],
            kinds: &'a [&'static str],
            os: WorkOs,
            architecture: WorkArchitecture,
            free: Free,
            holds: &'a [Held],
            unclean: bool,
            thread_targets: &'a [&'a Target],
            #[serde(skip_serializing_if = "<[String]>::is_empty")]
            thread_models: &'a [String],
            #[serde(skip_serializing_if = "<[String]>::is_empty")]
            missing_tools: &'a [String],
            native_profile: u8,
            /// It can give a run the tools of the lead of a workstream (WKS-049).
            lead_tools: bool,
            /// It can end a thread with each thread below it (WKS-058).
            tree_stops: bool,
        }
        let wire = ClaimWire {
            device: self.base.device,
            switch: self.base.switch,
            applications: self.applications,
            threads: self.threads,
            types: &self.types,
            kinds: &self.kinds,
            os: self.base.os,
            architecture: self.base.architecture,
            free: self.base.free,
            holds: &self.base.holds,
            unclean: self.base.unclean,
            thread_targets: &self.thread_targets,
            thread_models: &self.thread_models,
            missing_tools: &self.missing_tools,
            native_profile: if self.threads != Switch::On {
                0
            } else if cfg!(target_os = "linux") {
                2
            } else {
                u8::from(cfg!(target_os = "macos"))
            },
            lead_tools: self.threads == Switch::On && cfg!(unix),
            tree_stops: cfg!(unix),
        };
        let bytes = zeroize::Zeroizing::new(serde_json::to_vec(&wire).ok()?);
        (bytes.len() <= LIMIT).then_some(bytes)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::{
        config::{Config, home::Home, origin::Origin},
        remote_code::start_here::{share_models, shares_models},
    };
    use serde_json::{Value, json};

    #[test]
    fn model_sharing_is_opt_in_for_one_enrollment_and_can_be_withdrawn() {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::at(dir.path().join("daemon"));
        home.ensure().unwrap();
        let config = Config {
            device: Uuid::now_v7(),
            device_name: "machine".into(),
            hub: Origin::default_hub(),
        };
        assert!(share_models(&home, true).is_err());
        home.write_config(&config).unwrap();
        assert!(!shares_models(&home, &config));
        share_models(&home, true).unwrap();
        assert!(shares_models(&home, &config));
        let other = Config {
            device: Uuid::now_v7(),
            device_name: "machine".into(),
            hub: Origin::default_hub(),
        };
        assert!(!shares_models(&home, &other));
        share_models(&home, false).unwrap();
        assert!(!shares_models(&home, &config));
    }

    #[test]
    fn installed_ids_use_only_the_remaining_claim_budget_and_exclude_metadata() {
        let base: Claim = serde_json::from_value(json!({
            "device":Uuid::now_v7(), "switch":"off", "types":[], "kinds":[], "os":"linux",
            "architecture":"x86_64", "free":{"slots":1,"memoryBytes":0,"diskBytes":0}
        }))
        .unwrap();
        let targets = [Target {
            project: Uuid::now_v7(),
            folder: "/work".into(),
            program: agent_threads::drive::Program::Codex,
        }];
        let mut advert = Advertised::new(&base, Switch::Off, Switch::On, &targets);
        let before: Value = serde_json::from_slice(&advert.encode().unwrap()).unwrap();
        assert!(before.get("threadModels").is_none());
        assert_eq!(before["leadTools"], true, "WKS-049");
        let off = Advertised::new(&base, Switch::Off, Switch::Off, &targets);
        let off: Value = serde_json::from_slice(&off.encode().unwrap()).unwrap();
        assert_eq!(off["leadTools"], false);
        assert_eq!(off["treeStops"], true, "WKS-058: a stop needs no switch");
        advert.pack_models(&[
            json!({"id":"@ollama/test", "path":"/secret"}),
            json!({"id":"@ollama/test"}),
            json!({"id":"@lmstudio/bad id"}),
            json!({"id":"@local/8080/org/test", "key":"private", "runtime":"private"}),
            json!({"id":"@local/1234/test"}),
            json!({"id":"cloud"}),
        ]);
        assert_eq!(
            advert.thread_models,
            ["@ollama/test", "@local/8080/org/test"]
        );
        assert!(!String::from_utf8_lossy(&advert.encode().unwrap()).contains("private"));
        let rows = (0..128)
            .map(|n| json!({"id":format!("@lmstudio/{n:0200}")}))
            .collect::<Vec<_>>();
        advert.pack_models(&rows);
        let bytes = advert.encode().unwrap();
        assert!(bytes.len() <= LIMIT);
        assert!((2..128).contains(&advert.thread_models.len()));
        let after: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(after["threadTargets"], before["threadTargets"]);
        assert_eq!(after["threadModels"], json!(advert.thread_models));
    }
}
