use std::net::Ipv4Addr;

use compose_rules::{Node, Settings, forms::whole};

use super::{Approved, Port, Refusal, Transport, hash};

pub(super) fn checked(
    approved: &Approved,
    (compose, environment): (&[u8], Option<&[u8]>),
) -> Result<(), Refusal> {
    if hash(compose) != approved.compose_sha256
        || environment.map(hash) != approved.environment_sha256
    {
        return Err(Refusal::FileMismatch);
    }
    let compose = std::str::from_utf8(compose).map_err(|_| Refusal::FileMismatch)?;
    let environment =
        std::str::from_utf8(environment.unwrap_or_default()).map_err(|_| Refusal::FileMismatch)?;
    let checked = compose_rules::check(compose, environment, &Settings::default())
        .map_err(|_| Refusal::FileMismatch)?;
    let services = checked
        .document
        .get("services")
        .and_then(Node::entries)
        .ok_or(Refusal::FileMismatch)?;
    if checked.document.get("volumes").is_some()
        || services.len() != approved.images.len()
        || services
            .iter()
            .any(|(_, service)| service.get("volumes").is_some())
    {
        return Err(Refusal::FileMismatch);
    }
    let mut ports = Vec::new();
    for (name, service) in services {
        let image = service
            .get("image")
            .and_then(Node::text)
            .and_then(|image| image.split_once('@'))
            .map(|(_, digest)| digest)
            .ok_or(Refusal::FileMismatch)?;
        if !approved
            .images
            .iter()
            .any(|expected| expected.service == *name && expected.digest == image)
        {
            return Err(Refusal::FileMismatch);
        }
        match service.get("ports") {
            Some(Node::List(entries)) => {
                for entry in entries {
                    ports.push(port(entry, name)?);
                }
            }
            None => {}
            _ => return Err(Refusal::FileMismatch),
        }
    }
    ports.sort_unstable_by(|left, right| {
        (&left.service, left.target).cmp(&(&right.service, right.target))
    });
    if ports != approved.target.ports {
        return Err(Refusal::FileMismatch);
    }
    Ok(())
}

fn port(entry: &Node, name: &str) -> Result<Port, Refusal> {
    let number = |field: &str| {
        entry
            .get(field)
            .and_then(Node::text)
            .and_then(whole)
            .and_then(|number| u16::try_from(number).ok())
            .ok_or(Refusal::FileMismatch)
    };
    if entry.get("host_ip").and_then(Node::text) != Some("127.0.0.1")
        || !matches!(
            entry.get("protocol").and_then(Node::text),
            None | Some("tcp")
        )
    {
        return Err(Refusal::FileMismatch);
    }
    Ok(Port {
        service: name.to_owned(),
        target: number("target")?,
        published: number("published")?,
        address: Ipv4Addr::LOCALHOST,
        transport: Transport::Tcp,
    })
}
