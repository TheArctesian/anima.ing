//! What an install of one recipe starts: the final form that the applications program makes.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use anima_applications::{
    Frame, Pulled, final_form,
    settings::{Limits, Machine},
};
use catalogue::{
    Code, Recipe,
    entry::{Anima, Copy, Entry, HealthTest, Mark, Reach},
};
use compose_rules::{Checked, Node, Settings, forms::whole};

use crate::report::NotRun;

/// Where the test looks for an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// The published port of the machine, which people use.
    Machine(SocketAddr),
    /// The port in the container. The proxy of the engine accepts a TCP connection to a
    /// published port also when nothing listens in the container, so a TCP test looks here.
    Container,
}

/// A volume that must keep a file, and the path of a service that shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mounted {
    pub volume: String,
    pub service: String,
    pub target: String,
}

/// It has no `Debug`: the final form holds the generated secrets.
pub(crate) struct Prepared {
    pub entry: Entry,
    pub final_form: String,
    pub binds: Vec<String>,
    /// The service and the image of each service.
    pub images: Vec<(String, String)>,
    pub place: Place,
    pub marked: Vec<Mounted>,
}

fn services(document: &Node) -> &[(String, Node)] {
    document
        .get("services")
        .and_then(Node::entries)
        .unwrap_or(&[])
}

fn list<'a>(service: &'a Node, key: &str) -> &'a [Node] {
    match service.get(key) {
        Some(Node::List(all)) => all,
        _ => &[],
    }
}

fn place(document: &Node, test: &HealthTest) -> Place {
    if test.reach == Reach::Tcp {
        return Place::Container;
    }
    let target = test.port.to_string();
    let field = |port: &Node, key: &str| port.get(key).and_then(Node::text).map(str::to_owned);
    services(document)
        .iter()
        .filter(|(name, _)| *name == test.service)
        .flat_map(|(_, service)| list(service, "ports"))
        .filter(|port| field(port, "target").as_deref() == Some(target.as_str()))
        .find_map(|port| {
            let published = u16::try_from(whole(&field(port, "published")?)?).ok()?;
            let address = field(port, "host_ip")
                .and_then(|address| address.parse::<IpAddr>().ok())
                .filter(|address| !address.is_unspecified())
                .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
            Some(Place::Machine(SocketAddr::new(address, published)))
        })
        .unwrap_or(Place::Container)
}

/// The volumes of plain files. A database server can refuse to start with a file that is not
/// its own, and a cache promises nothing.
fn marked(document: &Node, anima: &Anima) -> Vec<Mounted> {
    let mount_of = |volume: &str| {
        services(document).iter().find_map(|(name, service)| {
            list(service, "volumes")
                .iter()
                .filter(|mount| mount.get("type").and_then(Node::text) == Some("volume"))
                .filter(|mount| mount.get("source").and_then(Node::text) == Some(volume))
                .filter(|mount| mount.get("read_only").and_then(Node::text) != Some("true"))
                .find_map(|mount| mount.get("target").and_then(Node::text))
                .map(|target| Mounted {
                    volume: volume.to_owned(),
                    service: name.clone(),
                    target: target.trim_end_matches('/').to_owned(),
                })
        })
    };
    anima
        .volumes
        .iter()
        .filter(|kept| matches!(kept.copy, Copy::Files | Copy::Sqlite))
        .filter_map(|kept| mount_of(&kept.volume))
        .collect()
}

fn random_value(bytes: u8) -> Result<String, getrandom::Error> {
    use std::fmt::Write as _;
    let mut value = vec![0_u8; bytes.into()];
    getrandom::fill(&mut value)?;
    let mut text = String::with_capacity(value.len() * 2);
    for byte in value {
        // A write to a `String` does not fail.
        let _ = write!(text, "{byte:02x}");
    }
    Ok(text)
}

fn environment(example: &str, anima: &Anima) -> Result<String, NotRun> {
    let mut failed = false;
    let text = catalogue::environment_file(example, &anima.generated, |name| {
        let bytes = anima.generated_bytes.get(name).copied().unwrap_or(32);
        random_value(bytes).unwrap_or_else(|_| {
            failed = true;
            String::new()
        })
    });
    if failed {
        Err(NotRun::NoRandomValue)
    } else {
        Ok(text)
    }
}

fn images(document: &Node) -> Vec<(String, String)> {
    services(document)
        .iter()
        .filter_map(|(name, service)| {
            Some((name.clone(), service.get("image")?.text()?.to_owned()))
        })
        .collect()
}

fn formed(
    checked: &Checked,
    settings: &Settings,
    (project, binds): (&str, &str),
    machine: &Machine,
) -> Result<final_form::FinalForm, NotRun> {
    let digests: Vec<Pulled> = images(&checked.document)
        .into_iter()
        .filter_map(|(service, image)| {
            let digest = image.split_once('@')?.1.to_owned();
            Some(Pulled {
                service,
                image,
                digest,
            })
        })
        .collect();
    let frame = Frame {
        project,
        binds,
        own: &Limits::after_install().own(machine),
        open_to_network: settings.open_to_network,
        digests: &digests,
        device_groups: &[],
    };
    final_form::formed(checked, &frame).map_err(|_| NotRun::RecipeRefused)
}

/// `binds` is the folder of the bind mounts of `project`.
pub(crate) fn prepared(
    recipe: &Recipe,
    (project, binds): (&str, &str),
    machine: &Machine,
) -> Result<Prepared, NotRun> {
    // The last failure on a machine is no reason not to test the entry again.
    let refused = catalogue::check(recipe)
        .into_iter()
        .any(|finding| finding.code != Code::MachineTestFailed);
    if refused {
        return Err(NotRun::RecipeRefused);
    }
    let (Some(entry), Some(compose), Some(example)) =
        (&recipe.entry, &recipe.compose, &recipe.environment)
    else {
        return Err(NotRun::RecipeRefused);
    };
    let entry: Entry = serde_json::from_str(entry).map_err(|_| NotRun::RecipeRefused)?;
    let settings = Settings {
        open_to_network: entry
            .anima
            .marks
            .iter()
            .any(|mark| matches!(mark, Mark::NetworkPort { .. })),
        label_prefixes: Vec::new(),
        graphics_processors: false,
    };
    let environment = environment(example, &entry.anima)?;
    let checked = compose_rules::check(compose, &environment, &settings)
        .map_err(|_| NotRun::RecipeRefused)?;
    let form = formed(&checked, &settings, (project, binds), machine)?;
    Ok(Prepared {
        final_form: form.text,
        binds: form.binds,
        images: images(&checked.document),
        place: place(&checked.document, &entry.anima.test),
        marked: marked(&checked.document, &entry.anima),
        entry,
    })
}

#[cfg(test)]
mod tests;
