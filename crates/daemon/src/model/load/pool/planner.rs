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
    pub upload: u64,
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
                    upload: peer - work,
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
mod tests;
