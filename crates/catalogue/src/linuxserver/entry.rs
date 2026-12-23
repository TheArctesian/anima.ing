//! The entry file of a generated recipe; its fields keep the order of Section 13.2.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::entry::{MachineTest, Reviewed, SignIn};

#[derive(Serialize)]
pub(super) struct Written<'a> {
    pub id: &'a str,
    pub name: &'a str,
    /// The text of Anima for the image, else its name, as in the assessment of the fleet; the
    /// generator writes no entry with no text of Anima (OD-HOST-128).
    pub description: &'a str,
    pub version: &'a str,
    pub author: &'static str,
    pub tags: Vec<String>,
    pub compose_url: &'static str,
    pub env_url: &'static str,
    pub documentation_url: &'a str,
    /// Always `null`, as in the entries that a person wrote: no icon of the publisher (OD-HOST-128).
    pub icon_url: (),
    pub anima: Anima<'a>,
}

#[derive(Serialize)]
pub(super) struct Anima<'a> {
    pub revision: u32,
    pub class: &'static str,
    pub origin: Origin<'a>,
    pub reviewed: &'a Reviewed,
    pub images: [Pinned<'a>; 1],
    pub marks: [(); 0],
    pub exceptions: [Exception<'a>; 1],
    pub streams: Vec<Stream>,
    pub optional: Vec<Device<'a>>,
    pub volumes: Vec<Kept<'a>>,
    pub generated: Vec<&'a str>,
    /// The credentials of a shell, each with its label (task H288).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub shown_once: BTreeMap<&'static str, &'static str>,
    /// How a person first signs in (task H324): what a person wrote, or the credential of a shell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_in: Option<SignIn>,
    pub test: Test<'a>,
    pub pinned: &'a str,
    pub last_test: MachineTest,
}

#[derive(Serialize)]
pub(super) struct Origin<'a> {
    pub from: &'static str,
    pub read: &'a str,
}

#[derive(Serialize)]
pub(super) struct Pinned<'a> {
    pub service: &'a str,
    pub image: String,
    pub tag: &'a str,
    pub resolved: &'a str,
    pub platforms: &'a [String],
}

#[derive(Serialize)]
pub(super) struct Exception<'a> {
    pub exception: &'static str,
    pub services: [&'a str; 1],
}

#[derive(Serialize)]
pub(super) struct Stream {
    pub port: u16,
    pub protocols: Vec<&'static str>,
}

#[derive(Serialize)]
pub(super) struct Device<'a> {
    pub part: &'static str,
    pub path: &'a str,
}

#[derive(Serialize)]
pub(super) struct Kept<'a> {
    pub volume: &'a str,
    pub copy: &'static str,
}

#[derive(Serialize)]
pub(super) struct Test<'a> {
    pub service: &'a str,
    pub port: u16,
    pub reach: &'static str,
    pub path: Option<&'static str>,
    pub statuses: [u16; 0],
    pub body: Option<&'static str>,
    pub limit_seconds: u32,
}
