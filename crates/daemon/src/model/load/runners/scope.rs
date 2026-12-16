//! A comparison belongs to one copy, hardware profile, software revision,
//! settings and admitted budgets. Stat identity changes on a rewritten file.
use super::{At, GIB, Loads, OnNode};
use crate::model::{
    fetch,
    load::{Memory, files},
    magnitude::{
        self,
        gguf::{number, skip, string},
    },
};
use sha2::{Digest as _, Sha256};
use std::{io::Read as _, os::unix::fs::MetadataExt as _, time::Duration};

#[derive(Clone, Debug)]
pub(super) struct Scope {
    pub id: String,
    pub drafts: u8,
    pub ram: u64,
    pub gpu: u64,
    pub margin: u64,
}

fn drafts(mut data: &[u8]) -> Option<u8> {
    if &number::<4>(&mut data)? != b"GGUF" || u32::from_le_bytes(number(&mut data)?) != 3 {
        return None;
    }
    let _tensors = number::<8>(&mut data)?;
    let count = u64::from_le_bytes(number(&mut data)?);
    let mut arch = None;
    let mut head = None;
    for _ in 0..count.min(4096) {
        let key = string(&mut data)?;
        let kind = u32::from_le_bytes(number(&mut data)?);
        match (key, kind) {
            ("general.architecture", 8) => arch = Some(string(&mut data)?),
            ("tokenizer.ggml.tokens", 9) => break,
            (_, 4) if key.ends_with(".nextn_predict_layers") => {
                let n = u32::from_le_bytes(number(&mut data)?);
                if n > 0 {
                    head = key.strip_suffix(".nextn_predict_layers");
                }
            }
            _ => skip(&mut data, kind)?,
        }
    }
    match arch? {
        "qwen35" | "qwen35moe" | "qwen4exp" if head == arch => Some(2),
        "qwen3" | "qwen3moe" | "qwen3next" | "qwen35" | "qwen35moe" | "qwen4exp" => Some(0),
        _ => None,
    }
}

fn shards(path: &std::path::Path) -> Option<Vec<std::path::PathBuf>> {
    let base = path.file_name()?.to_str()?.strip_suffix(".gguf")?;
    let Some((prefix, count)) = base.rsplit_once("-00001-of-") else {
        return base
            .rsplit_once("-of-")
            .is_none_or(|(_, n)| n.parse::<u32>().is_err())
            .then(|| vec![path.to_owned()]);
    };
    let n = count.parse::<usize>().ok()?;
    if !(2..=128).contains(&n) || count != format!("{n:05}") {
        return None;
    }
    Some(
        (1..=n)
            .map(|i| path.with_file_name(format!("{prefix}-{i:05}-of-{count}.gguf")))
            .collect(),
    )
}

fn profile(node: &OnNode) -> Option<(String, u64, u8)> {
    let mut hash = Sha256::new();
    hash.update(node.server.as_bytes());
    hash.update(node.held.copy.as_bytes());
    let mut size = 0u64;
    let mut data = Vec::new();
    for part in shards(&node.model)? {
        let (file, len) = files::open(&part).ok()?;
        if len == 0 {
            return None;
        }
        size = size.checked_add(len)?;
        let m = file.metadata().ok()?;
        hash.update(m.dev().to_le_bytes());
        hash.update(m.ino().to_le_bytes());
        hash.update(m.ctime().to_le_bytes());
        hash.update(m.ctime_nsec().to_le_bytes());
        hash.update(len.to_le_bytes());
        if part == node.model {
            file.take(256 << 10).read_to_end(&mut data).ok()?;
            hash.update(Sha256::digest(&data));
        }
    }
    Some((fetch::hex(&hash.finalize()), size, drafts(&data)?))
}

async fn device() -> Option<String> {
    let mut cmd = tokio::process::Command::new("/usr/bin/nvidia-smi");
    cmd.env_clear().kill_on_drop(true).args([
        "--query-gpu=uuid,driver_version,compute_cap,memory.total",
        "--format=csv,noheader,nounits",
    ]);
    let result = tokio::time::timeout(Duration::from_secs(4), cmd.output())
        .await
        .ok()?
        .ok()?;
    let text = String::from_utf8(result.stdout).ok()?;
    let fields: Vec<_> = text.trim().split(',').map(str::trim).collect();
    if !result.status.success() || fields.len() != 4 || !matches!(fields[2], "8.0" | "8.6" | "8.9")
    {
        return None;
    }
    Some(text)
}

impl Scope {
    pub(super) async fn read(loads: &Loads, at: &At<'_>, node: &OnNode) -> Option<Self> {
        let server = node.server;
        if !loads.pool.releases.contains(&server)
            || !loads.cuda.contains_key(&server)
            || !loads.can_sample()
            || loads.publication.is_none()
            || node.held.keep.pinned
            || node.projector.is_some()
            || at.usable.len() != 2
            || !magnitude::compatible(&node.settings)
            || node.settings.context_tokens != Some(4096)
            || !at.routers.contains_key(&server)
        {
            return None;
        }
        let (model, size, drafts) = profile(node)?;
        let ram = size.checked_add(4 * GIB)?;
        let avail = *at.usable.get(&Memory::Main)?;
        let gpu = *at.usable.get(&Memory::Gpu(0))? / (256 << 20) * (256 << 20);
        if ram > avail
            || gpu < 8 * GIB
            || !node
                .held
                .parts
                .iter()
                .all(|(k, v)| at.usable.get(k).is_some_and(|b| v <= b))
        {
            return None;
        }
        let board = device().await?;
        let cpu = std::thread::available_parallelism().ok()?.get();
        let tag = format!(
            "v1:b13146:1.8.5:12.8.93:4096:mtp{drafts}:{model}:{board}:{cpu}:{}:{gpu}:{ram}:{}",
            loads.policy_share,
            (avail - ram).min(8 * GIB) / (4 * GIB)
        );
        let id = fetch::hex(&Sha256::digest(tag));
        let cards = magnitude::cards().await?;
        let &[(_, free)] = cards.as_slice() else {
            return None;
        };
        let margin = free.checked_sub(gpu)?;
        if margin < GIB {
            return None;
        }
        Some(Self {
            id,
            drafts,
            ram,
            gpu,
            margin: (margin.div_ceil(1 << 20) + 256).max(2048),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drafts_require_matching_architecture_and_head() {
        let word = |s: &str| [(s.len() as u64).to_le_bytes().as_slice(), s.as_bytes()].concat();
        let mut data = b"GGUF".to_vec();
        data.extend(3u32.to_le_bytes());
        data.extend(1u64.to_le_bytes());
        data.extend(2u64.to_le_bytes());
        data.extend(word("general.architecture"));
        data.extend(8u32.to_le_bytes());
        data.extend(word("qwen35moe"));
        data.extend(word("qwen35moe.nextn_predict_layers"));
        data.extend(4u32.to_le_bytes());
        assert_eq!(drafts(&data), None);
        data.extend(0u32.to_le_bytes());
        assert_eq!(drafts(&data), Some(0));
        let pos = data.len() - 4;
        data[pos] = 1;
        assert_eq!(drafts(&data), Some(2));
        data[0] = 0;
        assert_eq!(drafts(&data), None);
    }
    #[test]
    fn counts_all_shards_and_requires_first_file() {
        use std::path::Path;
        let names = shards(Path::new("Q-00001-of-00002.gguf")).unwrap();
        assert_eq!(names[1], Path::new("Q-00002-of-00002.gguf"));
        assert!(shards(&names[1]).is_none());
        assert!(shards(Path::new("Q-00001-of-99999.gguf")).is_none());
        assert_eq!(shards(Path::new("Q.gguf")).unwrap().len(), 1);
    }
}
