//! Weight accounting from GGUF tensor offsets across every shard.
//! Allocate the CUDA suffix and output first, then a contiguous peer block.
use super::GIB;
use crate::model::magnitude::gguf::{cache, number, skip, string};
use std::fmt::Write as _;
use std::{io::Read, path::Path};

#[derive(Default)]
pub(super) struct Layout {
    layers: Vec<u64>,
    host: u64,
    output: u64,
    declared: Option<usize>,
    sparse: bool,
    cache: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Plan {
    pub ram: u64,
    pub gpu: u64,
    pub remote: u64,
    pub local_layers: usize,
    pub peer_layers: usize,
    pub deficit: u64,
}

const RUNTIME: u64 = GIB;

fn word(data: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(number(data)?))
}
fn count(data: &mut &[u8]) -> Option<u64> {
    Some(u64::from_le_bytes(number(data)?))
}

impl Layout {
    pub fn read(model: &Path) -> Option<Self> {
        let mut layout = Self {
            cache: cache::bytes(model, 4096),
            ..Self::default()
        };
        for entry in std::fs::read_dir(model.parent()?).ok()? {
            let path = entry.ok()?.path();
            if !path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("gguf"))
            {
                continue;
            }
            let (file, size) = super::super::files::open(&path).ok()?;
            let mut bytes = Vec::new();
            file.take(32 << 20).read_to_end(&mut bytes).ok()?;
            layout.shard(&bytes, size)?;
        }
        (layout.declared == Some(layout.layers.len())
            && !layout.layers.contains(&0)
            && layout.output > 0)
            .then_some(layout)
    }

    fn metadata(&mut self, data: &mut &[u8]) -> Option<u64> {
        let mut alignment = 32;
        for _ in 0..count(data)? {
            let key = string(data)?;
            let kind = word(data)?;
            match (key, kind) {
                ("general.alignment", 4) => alignment = u64::from(word(data)?),
                ("general.architecture", 8) => {
                    self.sparse = matches!(
                        string(data)?,
                        "deepseek4" | "qwen35moe" | "qwen3moe" | "qwen3next" | "deepseek2"
                    );
                }
                (k, 4) if k.ends_with(".block_count") => {
                    let n = usize::try_from(word(data)?).ok()?;
                    if !(1..=1024).contains(&n)
                        || self.declared.is_some_and(|previous| previous != n)
                    {
                        return None;
                    }
                    self.declared = Some(n);
                }
                _ => skip(data, kind)?,
            }
        }
        (alignment.is_power_of_two() && alignment <= 4096).then_some(alignment)
    }

    fn shard(&mut self, bytes: &[u8], size: u64) -> Option<()> {
        let mut data = bytes;
        if number::<4>(&mut data)? != *b"GGUF" || !matches!(word(&mut data)?, 2 | 3) {
            return None;
        }
        let tensors = count(&mut data)?;
        if tensors > 200_000 {
            return None;
        }
        let alignment = self.metadata(&mut data)?;
        let mut offsets = Vec::new();
        for _ in 0..tensors {
            let name = string(&mut data)?;
            let dims = word(&mut data)?;
            if !(1..=4).contains(&dims) {
                return None;
            }
            for _ in 0..dims {
                count(&mut data)?;
            }
            word(&mut data)?;
            offsets.push((count(&mut data)?, name));
        }
        let header = u64::try_from(bytes.len() - data.len())
            .ok()?
            .checked_next_multiple_of(alignment)?;
        self.host = self.host.checked_add(header)?;
        offsets.sort_unstable();
        self.weights(offsets, size.checked_sub(header)?)
    }

    fn weights(&mut self, offsets: Vec<(u64, &str)>, mut end: u64) -> Option<()> {
        for (offset, name) in offsets.into_iter().rev() {
            let n = end.checked_sub(offset)?;
            if n == 0 {
                return None;
            }
            let bucket = if let Some(block) = name.strip_prefix("blk.") {
                let i = block.split_once('.')?.0.parse::<usize>().ok()?;
                if i >= 1024 {
                    return None;
                }
                self.layers.resize(self.layers.len().max(i + 1), 0);
                self.layers.get_mut(i)?
            } else if name.starts_with("output.") || name.starts_with("output_norm.") {
                &mut self.output
            } else {
                &mut self.host
            };
            *bucket = bucket.checked_add(n)?;
            end = offset;
        }
        (end == 0).then_some(())
    }

    // Keep the maximal CUDA suffix. Try each whole peer prefix up to the
    // first resident fit. A larger split then has costs but no paging benefit.
    pub fn candidates(&self, ram: u64, gpu: u64, remote: u64) -> Vec<Plan> {
        self.enumerate(ram, gpu, remote).unwrap_or_default()
    }

    fn enumerate(&self, ram: u64, gpu: u64, remote: u64) -> Option<Vec<Plan>> {
        let work = RUNTIME.checked_add(self.cache)?;
        let fixed = self.host.checked_add(work)?;
        if ram < fixed {
            return None;
        }
        let mut layers = self.layers.iter().rev().copied().peekable();
        let mut local = work.checked_add(self.output)?;
        let mut local_layers = 0;
        while let Some(weight) = layers.next_if(|n| *n <= gpu.saturating_sub(local)) {
            local += weight;
            local_layers += 1;
        }
        if local_layers == 0 {
            return None;
        }
        let mut cpu = layers.clone().try_fold(fixed, u64::checked_add)?;
        let mut peer = work;
        let mut plans = Vec::new();
        for peer_layers in 0..=layers.len() {
            let deficit = cpu.saturating_sub(ram);
            if deficit == 0 || (self.sparse && deficit <= cpu / 4) {
                plans.push(Plan {
                    ram: ram.min(cpu),
                    gpu: local,
                    remote: if peer_layers == 0 { 0 } else { peer },
                    local_layers,
                    peer_layers,
                    deficit,
                });
            }
            if deficit == 0 {
                break;
            }
            let Some(weight) = layers.next_if(|n| *n <= remote.saturating_sub(peer)) else {
                break;
            };
            peer += weight;
            cpu -= weight;
        }
        Some(plans)
    }

    pub fn plan(&self, ram: u64, gpu: u64, remote: u64) -> Option<Plan> {
        self.candidates(ram, gpu, remote).pop()
    }
}

impl Plan {
    pub fn flags(self, port: Option<u16>) -> String {
        let total = self.local_layers + self.peer_layers + 1;
        let mut flags = format!("load-mode = mmap\nfit = off\ngpu-layers = {total}\n");
        if let Some(port) = port {
            // Put the split boundary halfway between layer indices to avoid rounding up.
            let first = 2 * self.peer_layers - 1;
            let last = 2 * total - first;
            let _ = write!(
                flags,
                "rpc = 127.0.0.1:{port}\ndevice = RPC0,CUDA0\nsplit-mode = layer\ntensor-split = {first},{last}\n"
            );
        } else {
            flags.push_str("device = CUDA0\n");
        }
        flags
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> Layout {
        Layout {
            layers: vec![2 * GIB; 12],
            host: GIB,
            output: GIB,
            declared: Some(12),
            sparse: true,
            cache: GIB,
        }
    }
    #[test]
    fn v1_replay_layer_budgets_and_context_growth() {
        let mut layout = example();
        let plans = |ram: u64, peer: u64| layout.candidates(ram * GIB, 11 * GIB, peer * GIB);
        let fit = plans(19, 12);
        assert_eq!(fit.len(), 1);
        assert_eq!(
            (fit[0].local_layers, fit[0].peer_layers, fit[0].deficit),
            (4, 0, 0)
        );
        let narrow = plans(15, 6);
        assert_eq!(
            narrow
                .iter()
                .map(|p| (p.peer_layers, p.deficit / GIB))
                .collect::<Vec<_>>(),
            [(0, 4), (1, 2), (2, 0)]
        );
        assert_eq!(plans(15, 0), narrow[..1]);
        assert!(plans(10, 0).is_empty());
        let remote = plans(10, 12);
        assert_eq!(remote.last().unwrap().peer_layers, 5);
        assert!(
            remote
                .iter()
                .all(|p| p.peer_layers > 0 && p.remote <= 12 * GIB)
        );
        layout.cache = 2 * GIB;
        assert!(layout.plan(10 * GIB, 11 * GIB, 12 * GIB).is_none());
    }

    #[test]
    fn whole_layers_use_minimal_remote_bytes_and_leave_output_local() {
        let layout = example();
        let fit = layout.plan(23 * GIB, 7 * GIB, 18 * GIB).unwrap();
        assert_eq!((fit.local_layers, fit.peer_layers, fit.remote), (2, 0, 0));
        assert!(!fit.flags(None).contains("rpc"));
        let split = layout.plan(18 * GIB, 7 * GIB, 18 * GIB).unwrap();
        assert_eq!((split.local_layers, split.peer_layers), (2, 3));
        assert_eq!(
            (split.gpu, split.remote, split.ram),
            (7 * GIB, 8 * GIB, 17 * GIB)
        );
        let flags = split.flags(Some(41234));
        assert!(flags.contains("gpu-layers = 6"));
        assert!(flags.contains("RPC0,CUDA0"));
        assert!(flags.contains("tensor-split = 5,7"));
        assert!(flags.contains("127.0.0.1:41234"));
    }

    #[test]
    fn partial_layer_headroom_and_paging_limit() {
        let mut layout = example();
        let split = layout.plan(18 * GIB, 7 * GIB, 8 * GIB - 1).unwrap();
        assert_eq!(split.peer_layers, 2);
        assert_eq!(split.deficit, GIB);
        assert!(layout.plan(16 * GIB, 7 * GIB, 0).is_none());
        assert!(layout.plan(16 * GIB, 7 * GIB, 10 * GIB).is_some());
        assert!(layout.plan(16 * GIB, 5 * GIB - 1, 30 * GIB).is_none());
        layout.sparse = false;
        assert!(layout.plan(18 * GIB, 7 * GIB, 8 * GIB - 1).is_none());
    }

    #[test]
    fn tensor_offsets_across_shards_are_checked() {
        let mut layout = Layout::default();
        layout
            .weights(vec![(0, "blk.0.a"), (23, "output.weight")], 40)
            .unwrap();
        layout
            .weights(vec![(0, "blk.0.b"), (30, "blk.1.a")], 90)
            .unwrap();
        assert_eq!(layout.layers, vec![53, 60]);
        assert_eq!(layout.output, 17);
        assert!(layout.weights(vec![(1, "blk.0.c")], 0).is_none());
        assert!(layout.weights(vec![(0, "blk.9999999.w")], 10).is_none());
        assert!(layout.shard(b"GGUF", 100).is_none());
    }
}
