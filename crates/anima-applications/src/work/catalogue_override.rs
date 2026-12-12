//! Exact Catalogue admission and create/inspect/start fence for disposable providers.
//!
//! A real provider must prove this interface before the applications program advertises H75.

use std::{
    collections::BTreeSet,
    net::Ipv4Addr,
    time::{Duration, Instant},
};

use sha2::{Digest as _, Sha256};

mod files;

#[cfg(test)]
mod tests;

const WINDOW: Duration = Duration::from_secs(60);
const PROBE_LIMIT: Duration = Duration::from_secs(8);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub service: String,
    pub target: u16,
    pub published: u16,
    pub address: Ipv4Addr,
    pub transport: Transport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Tcp,
    Udp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub request: String,
    pub revision: i32,
    pub application: String,
    pub device: String,
    pub plan_digest: [u8; 32],
    pub ports: Vec<Port>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub service: String,
    pub digest: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Approved {
    pub target: Target,
    pub admission_id: [u8; 16],
    pub compose_sha256: [u8; 32],
    pub environment_sha256: Option<[u8; 32]>,
    /// Exact pinned images in approved application start order.
    pub images: Vec<Image>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generation {
    /// Engine and boot identity observed on the same local authenticated connection.
    pub engine: String,
    pub policy: String,
}

pub struct Inventory {
    pub generation: Generation,
    /// The provider proved the complete Linux system Docker and network-policy profile.
    pub profile_verified: bool,
    pub managed: bool,
    /// False also covers an ambiguous IPv6, proxy or alternate namespace reading.
    pub complete: bool,
    pub project_absent: bool,
    /// Include overlapping wildcard, applicable dual-stack, and other allocations.
    pub conflicting_ports: BTreeSet<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Created {
    pub network_id: String,
    pub containers: Vec<String>,
}

pub struct Inspected {
    pub ids: Created,
    pub generation: Generation,
    pub attempt: [u8; 16],
    pub application: String,
    pub volumes_absent: bool,
    pub never_started: bool,
    /// Verified network identity, policy and attachments for every candidate container.
    pub network_verified: bool,
    /// Complete socket/allocation read excluding only these exact candidate IDs.
    pub bindings_uncontested: bool,
    pub images: Vec<Image>,
    pub complete_ports: Vec<Port>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("unsupported_machine")]
    UnsupportedMachine,
    #[error("management_disabled")]
    ManagementDisabled,
    #[error("inventory_incomplete")]
    InventoryIncomplete,
    #[error("host_port_in_use")]
    HostPortInUse,
    #[error("project_exists")]
    ProjectExists,
    #[error("check_expired")]
    CheckExpired,
    #[error("policy_changed")]
    PolicyChanged,
    #[error("file_mismatch")]
    FileMismatch,
    #[error("engine_start_refused")]
    EngineStartRefused,
    #[error("outcome_unconfirmed")]
    OutcomeUnconfirmed,
}

pub trait DisposableProvider {
    /// Read one coherent, complete snapshot without changing resources.
    ///
    /// # Errors
    /// The full local profile and inventory could not be determined before the deadline.
    fn observe(&mut self, target: &Target, deadline: Instant) -> Result<Inventory, Refusal>;

    /// Durably record ownership of the exact attempt before any engine effect.
    ///
    /// # Errors
    /// The record could not be established.
    fn record(
        &mut self,
        approved: &Approved,
        attempt: [u8; 16],
        deadline: Instant,
    ) -> Result<(), Refusal>;

    /// Create the reviewed candidate without starting workloads or attaching volumes.
    ///
    /// # Errors
    /// No exact candidate identities were confirmed. Do not retry an ambiguous result.
    fn create_only(
        &mut self,
        approved: &Approved,
        attempt: [u8; 16],
        deadline: Instant,
    ) -> Result<Created, Refusal>;

    /// Independently inspect every returned identity immediately before start.
    ///
    /// # Errors
    /// An identity or part of the binding could not be confirmed.
    fn inspect(&mut self, expected: &Created, deadline: Instant) -> Result<Inspected, Refusal>;

    /// Start exactly the independently verified IDs in approved order.
    ///
    /// # Errors
    /// The engine refused, or an exact start outcome is unavailable.
    fn start_exact(&mut self, inspected: &Inspected, deadline: Instant) -> Result<(), Refusal>;
}

struct Proof {
    target: Target,
    admission_id: [u8; 16],
    generation: Generation,
    expires: Instant,
}

/// One unspent proof per local application owner. The caller uses its existing managed-work lock.
#[derive(Default)]
pub struct Admission {
    proof: Option<Proof>,
}

impl Admission {
    /// Replace an unspent probe only with a new independently authorized check.
    ///
    /// # Errors
    /// The check did not observe a complete, eligible and collision-free target.
    pub fn check(
        &mut self,
        provider: &mut impl DisposableProvider,
        target: Target,
        admission_id: [u8; 16],
        started: Instant,
    ) -> Result<(), Refusal> {
        self.proof = None;
        let snapshot = provider.observe(&target, started + PROBE_LIMIT)?;
        if Instant::now() >= started + PROBE_LIMIT {
            return Err(Refusal::CheckExpired);
        }
        validate(&snapshot, &target)?;
        self.proof = Some(Proof {
            target,
            admission_id,
            generation: snapshot.generation,
            expires: started + WINDOW,
        });
        Ok(())
    }

    /// Consume the exact proof before effects, then start only an independently verified candidate.
    ///
    /// # Errors
    /// A proof or file does not match, a recheck failed, or the engine outcome is unconfirmed.
    pub fn apply(
        &mut self,
        provider: &mut impl DisposableProvider,
        approved: &Approved,
        files: (&[u8], Option<&[u8]>),
        (attempt, lease_end): ([u8; 16], Instant),
    ) -> Result<(), Refusal> {
        let proof = self
            .proof
            .as_ref()
            .filter(|proof| {
                proof.target == approved.target
                    && proof.admission_id == approved.admission_id
                    && Instant::now() < proof.expires
                    && Instant::now() < lease_end
            })
            .ok_or(Refusal::CheckExpired)?;
        if attempt == [0; 16] || attempt == approved.admission_id {
            return Err(Refusal::OutcomeUnconfirmed);
        }
        files::checked(approved, files)?;
        let deadline = proof.expires.min(lease_end);
        let generation = proof.generation.clone();
        validate_again(provider, &approved.target, &generation, deadline)?;
        self.proof = None;
        provider.record(approved, attempt, deadline)?;
        validate_again(provider, &approved.target, &generation, deadline)?;
        let created = provider.create_only(approved, attempt, lease_end)?;
        let inspected = provider.inspect(&created, lease_end)?;
        verify((&inspected, &created), approved, (&generation, attempt))?;
        if Instant::now() >= lease_end {
            return Err(Refusal::OutcomeUnconfirmed);
        }
        provider.start_exact(&inspected, lease_end)
    }
}

fn validate_again(
    provider: &mut impl DisposableProvider,
    target: &Target,
    expected: &Generation,
    deadline: Instant,
) -> Result<(), Refusal> {
    if Instant::now() >= deadline {
        return Err(Refusal::CheckExpired);
    }
    let current = provider.observe(target, deadline)?;
    if Instant::now() >= deadline {
        return Err(Refusal::CheckExpired);
    }
    if &current.generation != expected {
        return Err(Refusal::PolicyChanged);
    }
    validate(&current, target)
}

fn validate(inventory: &Inventory, target: &Target) -> Result<(), Refusal> {
    if !inventory.profile_verified {
        return Err(Refusal::UnsupportedMachine);
    }
    if !inventory.managed {
        return Err(Refusal::ManagementDisabled);
    }
    if !inventory.complete {
        return Err(Refusal::InventoryIncomplete);
    }
    if !inventory.project_absent {
        return Err(Refusal::ProjectExists);
    }
    if target
        .ports
        .iter()
        .any(|port| inventory.conflicting_ports.contains(&port.published))
    {
        return Err(Refusal::HostPortInUse);
    }
    Ok(())
}

fn verify(
    (inspected, created): (&Inspected, &Created),
    approved: &Approved,
    (observed, attempt): (&Generation, [u8; 16]),
) -> Result<(), Refusal> {
    if &inspected.generation != observed {
        return Err(Refusal::PolicyChanged);
    }
    let ids: BTreeSet<&str> = created.containers.iter().map(String::as_str).collect();
    if created != &inspected.ids
        || created.network_id.is_empty()
        || ids.contains("")
        || ids.len() != created.containers.len()
        || ids.len() != approved.images.len()
        || ids.is_empty()
        || inspected.attempt != attempt
        || inspected.application != approved.target.application
        || !inspected.volumes_absent
        || !inspected.never_started
        || !inspected.network_verified
        || !inspected.bindings_uncontested
        || inspected.images != approved.images
        || inspected.complete_ports != approved.target.ports
    {
        return Err(Refusal::OutcomeUnconfirmed);
    }
    Ok(())
}

fn hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
