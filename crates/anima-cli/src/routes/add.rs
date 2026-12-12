//! `anima route add`: direct submission needs a login and the existing second-factor policy. A public
//! stream needs a protocol with its own sign-in and TLS, and the hub never picks a port by itself.

use super::documents::{RouteAdd, route_add};
use super::{request, shown};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::text::enum_name;

#[derive(Debug, clap::Args)]
pub struct AddArgs {
    /// The DNS name, such as `photos.example.com`.
    name: String,
    /// Prepare a private web route; a signed-in operator must register it in a browser.
    #[arg(long)]
    prepare: bool,
    /// The application's ID.
    #[arg(long)]
    application: String,
    /// The device's ID.
    #[arg(long)]
    device: String,
    /// The port of the application; not for a redirect. The route serves only when the hub's
    /// record of the application names this device and this port.
    #[arg(long)]
    port: Option<i64>,
    /// What the route carries.
    #[arg(long, value_enum, default_value = "web")]
    kind: KindArg,
    /// Who may reach it: only the devices of the network of Anima, or the internet.
    #[arg(long, value_enum, default_value = "private")]
    access: AccessArg,
    /// The port of the hub that a stream listens on (1024 or more, in the range of the hub).
    #[arg(long)]
    listen_port: Option<i64>,
    /// The protocol of a stream, needed when it is public: imaps (993), pop3s (995), smtps
    /// (465), ldaps (636), xmpps (5223) over TCP; openvpn (1194), wireguard (51820) over UDP.
    /// The usual port is a hint only.
    #[arg(long)]
    protocol: Option<String>,
    /// The one `https://` address of a redirect.
    #[arg(long)]
    redirect_to: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum KindArg {
    Web,
    Redirect,
    TcpStream,
    UdpStream,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum AccessArg {
    Private,
    Public,
}

impl AddArgs {
    /// Asks for confirmation (`--yes` skips it), adds the route and prints it.
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if self.prepare {
            return self.prepare(invocation).await;
        }
        invocation.prompter.confirm(&self.question())?;
        let input = route_add::ApplicationRouteInput {
            name: self.name,
            application_id: self.application,
            device_id: self.device,
            port: self.port,
            kind: match self.kind {
                KindArg::Web => route_add::ApplicationRouteKind::WEB,
                KindArg::Redirect => route_add::ApplicationRouteKind::REDIRECT,
                KindArg::TcpStream => route_add::ApplicationRouteKind::TCP_STREAM,
                KindArg::UdpStream => route_add::ApplicationRouteKind::UDP_STREAM,
            },
            access: match self.access {
                AccessArg::Private => route_add::ApplicationRouteAccess::PRIVATE,
                AccessArg::Public => route_add::ApplicationRouteAccess::PUBLIC,
            },
            listen_port: self.listen_port,
            protocol: self.protocol,
            redirect_to: self.redirect_to,
        };
        let added = invocation
            .hub()?
            .run::<RouteAdd>(route_add::Variables { input })
            .await?
            .add_application_route;
        invocation.output.data(&added.route, shown::record)?;
        if added.same_site_as_hub {
            invocation.output.note(
                "The name shares its domain with the hub: a page of the application can send \
                 requests to the hub with its cookies.",
            );
        }
        Ok(())
    }

    fn question(&self) -> String {
        let audience = match self.access {
            AccessArg::Private => "devices on the Anima network",
            AccessArg::Public => "the internet",
        };
        let target = format!(
            "application {:?} on device {:?}",
            self.application, self.device
        );
        match self.kind {
            KindArg::Web => {
                if self.access == AccessArg::Public {
                    format!(
                        "Make the application public on the internet as {}? It is then open to each person.",
                        self.name
                    )
                } else {
                    format!(
                        "Open {} to each node of the network of Anima: each device, machine and container on it?",
                        self.name
                    )
                }
            }
            KindArg::Redirect => format!(
                "Register {:?} for {audience} to redirect to {:?}, associated with {target}?",
                self.name,
                self.redirect_to.as_deref().unwrap_or("unspecified")
            ),
            KindArg::TcpStream | KindArg::UdpStream => {
                let transport = if self.kind == KindArg::TcpStream {
                    "TCP"
                } else {
                    "UDP"
                };
                let port = self
                    .port
                    .map_or_else(|| "unspecified".to_owned(), |port| port.to_string());
                let listen = self
                    .listen_port
                    .map_or_else(|| "unspecified".to_owned(), |port| port.to_string());
                let protocol = self.protocol.as_deref().unwrap_or("unspecified");
                format!(
                    "Register {:?} for {audience} as a {transport} stream from Hub port {listen} to port {port} of {target} (protocol {protocol:?})?",
                    self.name
                )
            }
        }
    }

    async fn prepare(self, invocation: &Invocation) -> Result<(), Failure> {
        if self.kind != KindArg::Web
            || self.access != AccessArg::Private
            || self.listen_port.is_some()
            || self.protocol.is_some()
            || self.redirect_to.is_some()
        {
            return Err(Failure::Usage {
                message: "--prepare accepts only a private web route with an explicit published TCP port.".to_owned(),
                hint: None,
            });
        }
        let port = self
            .port
            .ok_or_else(|| Failure::missing("A published TCP port", "--port"))?;
        let receipt = request::prepare(
            &invocation.hub()?,
            (self.name, self.application, self.device, port),
        )
        .await?;
        invocation.output.data(&receipt, |row| {
            request::show(
                (&row.name, &row.device_name, row.published_port),
                (&row.id, &enum_name(&row.state), &row.review_path),
                (
                    row.route_id.as_deref(),
                    row.waits_for.as_ref().map(enum_name).as_deref(),
                    row.blocker.as_ref().map(enum_name).as_deref(),
                ),
            )
        })
    }
}
