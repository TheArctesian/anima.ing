//! Servers in a person's own cloud account (CVM-030), with the API of Hetzner and the release
//! host played by [`cloud::FakeCloud`] and the link by a fake control socket.

mod accounts;
mod cloud;
mod ending;
mod importing;
mod limits;
mod making;
mod permission;
mod removing;
mod several;
mod yard;

pub use cloud::NoCloud;
