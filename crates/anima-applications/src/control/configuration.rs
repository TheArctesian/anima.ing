//! Only the exact committed restart declarations may leave the applications owner.

use std::{collections::BTreeMap, fmt};

use anima_applications_wire::configuration::{
    MAX_BYTES, MAX_SERVICES, Mode, Policy, Projection, RestartDeclaration,
};
use compose_rules::forms::{RestartPolicy, is_name, restart_policy};
use serde::{Deserialize, Deserializer};
use zeroize::Zeroizing;

use crate::{Folders, Pulled, execution::files::Store, final_form::image_by_digest};

use super::apply::records;

const FINAL_FORM_BYTES: u64 = 32 * 1024 * 1024;

pub(super) fn recorded(store: &Store<'_>, folders: &Folders, project: &str) -> Option<Projection> {
    let records = records::committed(store, folders).ok()??;
    let bytes = Zeroizing::new(
        store
            .read_small_file(&folders.final_form(), FINAL_FORM_BYTES)
            .ok()?,
    );
    project_form(&bytes, project, &records)
}

#[derive(Deserialize)]
struct Form {
    name: String,
    services: MemberForms,
}

struct MemberForms(BTreeMap<String, MemberForm>);

#[derive(Deserialize)]
struct MemberForm {
    image: String,
    restart: Option<String>,
}

struct MemberMap;

impl<'de> serde::de::Visitor<'de> for MemberMap {
    type Value = MemberForms;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a bounded map of canonical service names")
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(
        self,
        mut access: A,
    ) -> Result<Self::Value, A::Error> {
        let mut entries = BTreeMap::new();
        while let Some(name) = access.next_key::<String>()? {
            if entries.len() == MAX_SERVICES || !is_name(&name) || entries.contains_key(&name) {
                return Err(serde::de::Error::custom("invalid service identity"));
            }
            entries.insert(name, access.next_value()?);
        }
        Ok(MemberForms(entries))
    }
}

impl<'de> Deserialize<'de> for MemberForms {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        source.deserialize_map(MemberMap)
    }
}

fn project_form(bytes: &[u8], project: &str, records: &[Pulled]) -> Option<Projection> {
    let Form { name, services } = serde_json::from_slice(bytes).ok()?;
    let mut services = services.0;
    if name != project || services.len() != records.len() {
        return None;
    }
    let mut values = Vec::with_capacity(records.len());
    for record in records {
        let form = services.remove(&record.service)?;
        if form.image != image_by_digest(&record.image, &record.digest) {
            return None;
        }
        let restart_policy = match form.restart {
            Some(word) => Some(policy(restart_policy(&word)?)),
            None => None,
        };
        values.push(RestartDeclaration {
            service: record.service.clone(),
            restart_policy,
        });
    }
    values.sort_unstable_by(|left, right| left.service.cmp(&right.service));
    let projection = Projection { services: values };
    (projection.valid(is_name) && serde_json::to_vec(&projection).ok()?.len() <= MAX_BYTES)
        .then_some(projection)
}

fn policy(policy: RestartPolicy) -> Policy {
    let (mode, failure_limit) = match policy {
        RestartPolicy::No => (Mode::No, None),
        RestartPolicy::Always => (Mode::Always, None),
        RestartPolicy::UnlessStopped => (Mode::UnlessStopped, None),
        RestartPolicy::OnFailure(limit) => (Mode::OnFailure, limit.map(|limit| limit.to_string())),
    };
    Policy {
        mode,
        failure_limit,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::project_form;
    use crate::Pulled;

    #[test]
    fn configuration_is_exact_to_the_committed_form_and_produces_no_private_fields() {
        let digest = format!("sha256:{}", "a".repeat(64));
        let pulled = Pulled {
            service: "web".to_owned(),
            image: "example.invalid/web:1".to_owned(),
            digest,
        };
        let image = crate::final_form::image_by_digest(&pulled.image, &pulled.digest);
        let form = json!({"name":"anima-exact","services":{"web":{
            "image":image, "restart":"on-failure:000", "command":"synthetic-command-marker",
            "environment":{"VALUE":"synthetic-env-marker"},"depends_on":{"other":{"restart":true}}
        }}});
        let bytes = serde_json::to_vec(&form).unwrap();
        let proof = project_form(&bytes, "anima-exact", std::slice::from_ref(&pulled)).unwrap();
        let public = serde_json::to_value(&proof).unwrap();
        assert_eq!(
            public,
            json!({"services":[{"service":"web","restartPolicy":{"mode":"on_failure","failureLimit":"0"}}]})
        );
        let reading = anima_applications_wire::reliability::ladder(
            None,
            proof.services.iter().any(|service| {
                service.restart_policy.as_ref().is_some_and(|policy| {
                    anima_applications_wire::reliability::restarts_exit(policy.mode)
                })
            }),
        );
        assert!(reading.action.supervisor_restarts_exit);
        assert!(!reading.action.moves_workload);
        assert!(!reading.action.rolls_back);
        assert_eq!(reading.downtime_threshold_seconds, 15 * 60);
        assert!(!format!("{proof:?}").contains("web"));
        assert!(project_form(&bytes, "anima-wrong", std::slice::from_ref(&pulled)).is_none());
        let duplicate = form.to_string().replace(
            r#""restart":"on-failure:000""#,
            r#""restart":"on-failure:000","restart":"always""#,
        );
        assert!(project_form(duplicate.as_bytes(), "anima-exact", &[pulled]).is_none());
    }
}
