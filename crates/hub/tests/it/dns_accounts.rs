//! The accounts of the person at a DNS provider (HOST-076), with the API of Cloudflare played by
//! [`cloudflare::FakeCloudflare`]. No test reaches a real account.

mod changes;
mod cloudflare;
mod connecting;
mod limits;
mod second_factor;
mod turns;
mod yard;
