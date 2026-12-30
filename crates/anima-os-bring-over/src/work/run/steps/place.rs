//! The step that makes the files visible.
use super::{Run, shared};
use crate::{
    Error, Result,
    engine::staging::{Spot, Staging},
    path::SourcePath,
    private,
};

pub(super) enum Placed {
    All,
    /// A name was taken. The record says what has its name, and the rest is still here.
    Some,
    /// The private folder is gone, and nobody can say that the files have their names.
    Lost,
}

/// A path at the source, and where its copy is now.
pub(super) type Spots = Vec<(SourcePath, Spot)>;

impl Run<'_> {
    pub(super) fn spots(
        &self,
        staging: &Staging,
        brought: &[(usize, SourcePath)],
    ) -> Result<Spots> {
        if self.record.is_whole() {
            let path = |spot: Spot| Ok((spot.name.clone().try_into()?, spot));
            return staging.whole()?.into_iter().map(path).collect();
        }
        let spot = |(index, path): &(usize, SourcePath)| {
            let spot = Spot {
                inside: None,
                staged: index.to_string(),
                name: path.last().to_owned(),
            };
            (path.clone(), spot)
        };
        Ok(brought.iter().map(spot).collect())
    }

    /// Give the finished folders their names. The maintenance lock is held only here, so that
    /// nobody removes the shared folder at the same time.
    pub(super) fn place(&mut self) -> Result<Placed> {
        let _short = self.setting.host.short_step()?;
        let shared = shared(&self.shelf()?.path)?;
        let staging = Staging::find(shared, self.record.id, self.record.staging)?;
        let spots: Option<Spots> = private::read(&self.setting.placing(self.record.id))?;
        let (Some(staging), Some(spots)) = (staging, spots) else {
            return Ok(Placed::Lost);
        };
        let all: Vec<_> = spots.iter().map(|(_, spot)| spot.clone()).collect();
        match staging.place(&all) {
            Ok(()) => return Ok(Placed::All),
            Err(Error::NameTaken) => {}
            Err(error) => return Err(error),
        }
        let mut waiting = crate::engine::Amount::default();
        for (path, spot) in spots {
            if staging.holds(&spot)? {
                let amount = staging.amount(Some(&spot))?;
                waiting.files += amount.files;
                waiting.bytes += amount.bytes;
            } else {
                self.record.placed.insert(path);
            }
        }
        if let Some(check) = &self.record.check
            && !self.record.placed.is_empty()
        {
            let done = &mut self.record.placed_amount;
            done.files += check.files.saturating_sub(waiting.files);
            done.bytes += check.bytes.saturating_sub(waiting.bytes);
        }
        Ok(Placed::Some)
    }
}
