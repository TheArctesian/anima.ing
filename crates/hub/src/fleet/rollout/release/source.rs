//! What the program of the hub trusts about a release: the public key and its own version (ROL-007, ROL-051).

use updater_signature::{PublicKey, SignatureError};

use crate::fleet::builds::Version;

/// The updater public key of the stable releases, the same text as `plugins.updater.pubkey` in
/// `tauri.conf.json` (UPD-012, OD-ROL-2). It is in the program of the hub, not in its
/// configuration (ROL-007); a test holds it equal to the key of the application.
pub const PUBLIC_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDU5NDNEQUVBNzA4NEU2NzcKUldSMzVvUnc2dHBEV1FrdklIYktINWhRZ0V6T1RYZ0svQzRpM0dOSGxQN2hwRklOUGRJY3ZpTG4K";

/// The key of [`PUBLIC_KEY`].
///
/// # Errors
///
/// Only when the constant is not a minisign public key, which a test refuses.
pub fn public_key() -> Result<PublicKey, SignatureError> {
    PublicKey::from_key_file(PUBLIC_KEY)
}

/// The release version of this program: `ANIMA_VERSION` of the release build (the desktop bundle
/// and the hub image set it). `None` for a build with no release version, which then fetches no
/// release by itself (ROL-051).
#[must_use]
pub fn hub_release() -> Option<Version> {
    option_env!("ANIMA_VERSION").and_then(|text| text.parse().ok())
}
