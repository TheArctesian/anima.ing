//! `build.rs` builds the texts of `entries/` into each binary, so the hub reads no file at run time.

use crate::{
    Recipe,
    gpu::{Backend, GpuForm},
};

/// The entry file, the Compose file, the example environment file and the GPU forms in the
/// order of [`Backend::ALL`]; `None` for a missing one.
struct Folder {
    name: &'static str,
    texts: [Option<&'static str>; 5],
}

const SHIPPED: &[Folder] = include!(concat!(env!("OUT_DIR"), "/shipped.rs"));

/// Each recipe of `entries/`, as it was when the binary was built. The caller runs
/// [`crate::check`] on each one: a recipe with a finding is not listed.
#[must_use]
pub fn shipped() -> Vec<Recipe> {
    SHIPPED
        .iter()
        .map(|folder| {
            let [entry, compose, environment, cuda, rocm] =
                folder.texts.map(|text| text.map(str::to_owned));
            let gpu_forms = Backend::ALL
                .into_iter()
                .zip([cuda, rocm])
                .filter_map(|(backend, compose)| {
                    Some(GpuForm {
                        backend,
                        compose: compose?,
                    })
                })
                .collect();
            Recipe {
                folder: folder.name.to_owned(),
                entry,
                compose,
                environment,
                gpu_forms,
            }
        })
        .collect()
}
