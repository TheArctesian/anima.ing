//! The step that makes the files visible.
use super::{Run, shared};
use crate::{
    Error, Result,
    engine::{
        Amount,
        staging::{Spot, Staging},
    },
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
        let Some((staging, spots)) = self.staged()? else {
            return Ok(Placed::Lost);
        };
        let all: Vec<_> = spots.iter().map(|(_, spot)| spot.clone()).collect();
        match staging.place(&all) {
            Ok(()) => return Ok(Placed::All),
            Err(Error::NameTaken) => {}
            Err(error) => return Err(error),
        }
        self.note_placed(&staging, spots)?;
        Ok(Placed::Some)
    }

    /// `None`: the private folder or the list of its names is lost.
    fn staged(&self) -> Result<Option<(Staging, Spots)>> {
        let shared = shared(&self.shelf()?.path)?;
        let staging = Staging::find(shared, self.record.id, self.record.staging)?;
        // A damaged list never gets better.
        let spots = private::read_sound(&self.setting.placing(self.record.id))?;
        Ok(staging.zip(spots))
    }

    /// How far the step came that a person stopped.
    pub(super) fn look_after_stop(&mut self) -> Result<Placed> {
        let Some((staging, spots)) = self.staged()? else {
            return Ok(Placed::Lost);
        };
        if self.note_placed(&staging, spots)? {
            Ok(Placed::Some)
        } else {
            Ok(Placed::All)
        }
    }

    /// Write into the record what has its name now. The answer is whether something has none.
    fn note_placed(&mut self, staging: &Staging, spots: Spots) -> Result<bool> {
        let mut placed = Vec::new();
        let mut waiting: Option<Amount> = None;
        for (path, spot) in spots {
            if staging.holds(&spot)? {
                let amount = staging.amount(&spot)?;
                let waiting = waiting.get_or_insert_default();
                waiting.files += amount.files;
                waiting.bytes += amount.bytes;
            } else {
                placed.push(path);
            }
        }
        if waiting.is_none() {
            return Ok(false);
        }
        self.record.placed.extend(placed);
        let waiting = waiting.unwrap_or_default();
        if let Some(check) = &self.record.check
            && !self.record.placed.is_empty()
        {
            let done = &mut self.record.placed_amount;
            done.files += check.files.saturating_sub(waiting.files);
            done.bytes += check.bytes.saturating_sub(waiting.bytes);
        }
        Ok(true)
    }
}
