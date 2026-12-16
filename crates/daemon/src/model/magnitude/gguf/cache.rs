//! FP16 key and value buffers. An incomplete header can never reduce the policy allowance.
use super::{number, skip, string};
use daemon_core::model_work::command::PARALLEL_SLOTS;
use std::path::Path;

const FLOOR: u64 = 256 << 10;

#[derive(Default)]
struct Attention {
    layers: u64,
    embedding: u64,
    heads: u64,
    kv: Option<u64>,
    key: Option<u64>,
    value: Option<u64>,
}

impl Attention {
    fn read(mut bytes: &[u8]) -> Self {
        let mut h = Self::default();
        let _fields = h.scan(&mut bytes);
        h
    }

    // Some tokenizers exceed the prefix limit. Keep complete fields seen before them.
    fn scan(&mut self, bytes: &mut &[u8]) -> Option<()> {
        if &number::<4>(bytes)? != b"GGUF" || !matches!(u32::from_le_bytes(number(bytes)?), 2 | 3) {
            return None;
        }
        let _tensors = number::<8>(bytes)?;
        for _ in 0..u64::from_le_bytes(number(bytes)?) {
            let key = string(bytes)?;
            let kind = u32::from_le_bytes(number(bytes)?);
            if kind != 4 {
                skip(bytes, kind)?;
                continue;
            }
            let n = u64::from(u32::from_le_bytes(number(bytes)?));
            match key.split_once('.').map(|(_, suffix)| suffix) {
                Some("block_count") => self.layers = n,
                Some("embedding_length") => self.embedding = n,
                Some("attention.head_count") => self.heads = n,
                Some("attention.head_count_kv") => self.kv = Some(n),
                Some("attention.key_length") => self.key = Some(n),
                Some("attention.value_length") => self.value = Some(n),
                _ => {}
            }
        }
        Some(())
    }

    fn bytes(&self, context: u32, slots: u32) -> u64 {
        let width = self.embedding.checked_div(self.heads).unwrap_or(0);
        let key = self.key.unwrap_or(width);
        let value = self.value.unwrap_or(width);
        let token = self
            .layers
            .saturating_mul(self.kv.unwrap_or(self.heads))
            .saturating_mul(key.saturating_add(value))
            .saturating_mul(2);
        FLOOR
            .max(token)
            .saturating_mul(context.into())
            .saturating_mul(slots.into())
    }
}

pub(in crate::model) fn bytes(path: &Path, context: u32) -> u64 {
    let prefix = super::prefix(path).unwrap_or_default();
    Attention::read(&prefix).bytes(context, PARALLEL_SLOTS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_metadata_grows_the_floor_per_slot_and_context() {
        let mut h = Attention::default();
        assert_eq!(h.bytes(4096, 1), 1 << 30);
        h.layers = 64;
        h.embedding = 8192;
        h.heads = 64;
        h.kv = Some(16);
        assert_eq!(h.bytes(4096, 1), 2 << 30);
        assert_eq!(h.bytes(8192, 2), 8 << 30);
        h.key = Some(256);
        assert_eq!(h.bytes(4096, 1), 3 << 30);
        h.layers = u64::MAX;
        assert_eq!(h.bytes(u32::MAX, 1), u64::MAX);
    }

    #[test]
    fn parse_key_and_value_widths_before_a_truncated_tokenizer() {
        let mut bytes = b"GGUF".to_vec();
        bytes.extend(3u32.to_le_bytes());
        bytes.extend(0u64.to_le_bytes());
        bytes.extend(5u64.to_le_bytes());
        for (name, n) in [
            ("m.block_count", 64u32),
            ("m.attention.head_count_kv", 16),
            ("m.attention.key_length", 128),
            ("m.attention.value_length", 256),
        ] {
            bytes.extend((name.len() as u64).to_le_bytes());
            bytes.extend(name.as_bytes());
            bytes.extend(4u32.to_le_bytes());
            bytes.extend(n.to_le_bytes());
        }
        assert_eq!(Attention::read(&bytes).bytes(4096, 1), 3 << 30);
        assert_eq!(Attention::read(&bytes[..30]).bytes(4096, 1), 1 << 30);
    }
}
