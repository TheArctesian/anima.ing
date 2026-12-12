use super::{Entry, MachineTest};

impl Entry {
    /// Image digests in the order declared by the pinned recipe.
    #[must_use]
    pub fn image_digests(&self) -> Vec<&str> {
        self.anima
            .images
            .iter()
            .filter_map(|pinned| pinned.image.split_once('@').map(|(_, digest)| digest))
            .collect()
    }

    /// The shipped default has a passing machine test on these same image digests.
    #[must_use]
    pub fn tested_with_its_images(&self) -> bool {
        let MachineTest::Passed { digests, .. } = &self.anima.last_test else {
            return false;
        };
        let own = self.image_digests();
        !own.is_empty()
            && own.len() == digests.len()
            && own.iter().zip(digests).all(|(left, right)| *left == right)
    }
}
