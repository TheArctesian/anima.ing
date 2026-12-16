//! Keep samples from different runtimes, contexts and copies separate.
use super::{ModelSpeed, Sample, Target};
use std::fmt::Write as _;

pub(super) struct Group<'a> {
    target: Target<'a>,
    newest: Option<&'a Sample>,
}

impl<'a> Group<'a> {
    pub(super) fn select(target: Target<'a>, samples: &'a [Sample]) -> Self {
        let mut group = Self {
            target,
            newest: None,
        };
        // Prefer direct measurements over transfers. The query returns latest first.
        let usable = |s: &&Sample| {
            s.backend.as_deref().is_none_or(|b| b == target.backend)
                && target.context.zip(s.context).is_none_or(|(asked, loaded)| {
                    let actual = loaded.unsigned_abs();
                    actual >= asked.div_ceil(2) && actual <= asked.saturating_mul(2)
                })
        };
        group.newest = samples
            .iter()
            .filter(usable)
            .find(|s| group.direct(s))
            .or_else(|| samples.iter().find(usable));
        group
    }
    pub(super) fn includes(&self, sample: &Sample) -> bool {
        self.newest.is_some_and(|last| {
            last.engine == sample.engine
                && last.backend == sample.backend
                && last.release == sample.release
                && last.context == sample.context
                && last.local_layers == sample.local_layers
        })
    }
    pub(super) fn direct(&self, sample: &Sample) -> bool {
        sample.repository == self.target.repo
            && sample.size.try_into().ok() == Some(self.target.size)
            && self.target.variant.is_none_or(|(revision, quantisation)| {
                sample.revision == revision && sample.quantisation == quantisation
            })
    }
    pub(super) fn describe(&self, speed: &mut ModelSpeed, samples: &[Sample]) {
        let Some(last) = self.newest else { return };
        if let (Some(engine), Some(backend), Some(release)) =
            (&last.engine, &last.backend, &last.release)
        {
            let _ = write!(speed.basis, " · {engine} {release} on {backend}");
        }
        let _ = write!(
            speed.basis,
            " · latest sample {} min ago",
            last.age.max(0) / 60
        );
        let mut warm = Vec::new();
        let mut wait = Vec::new();
        for s in samples
            .iter()
            .filter(|s| self.direct(s) && self.includes(s))
        {
            if s.waited_ms > 0 {
                wait.push(s.waited_ms);
            } else if let Some(ms) = s.first_byte_ms {
                warm.push(ms);
            }
        }
        for (label, mut values) in [("warm first byte", warm), ("load wait", wait)] {
            if values.len() >= 3 {
                values.sort_unstable();
                let n = values.len();
                let ms = values[(n - 1) / 2].midpoint(values[n / 2]);
                let _ = write!(speed.basis, " · median {label} {ms} ms");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measurements_are_bound_to_revision_backend_context_and_engine() {
        let sample = |revision: &str, backend: &str, engine: &str, context: i64| Sample {
            revision: revision.to_owned(),
            quantisation: "q4".into(),
            repository: "q".into(),
            size: 42,
            engine: Some(engine.into()),
            backend: Some(backend.into()),
            context: Some(context),
            ..Sample::default()
        };
        let rows = [
            sample("b", "cuda", "magnitude", 4096),
            sample("a", "cpu", "llama.cpp", 4096),
            sample("a", "cuda", "llama.cpp", 65536),
            sample("a", "cuda", "magnitude", 4096),
            sample("a", "cuda", "llama.cpp", 4096),
        ];
        let group = Group::select(
            Target {
                size: 42,
                repo: "q",
                variant: Some(("a", "q4")),
                backend: "cuda",
                context: Some(4096),
            },
            &rows,
        );
        let candidates: Vec<_> = rows
            .iter()
            .enumerate()
            .filter(|(_, s)| group.includes(s) && group.direct(s))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(candidates, [3]);
    }
}
