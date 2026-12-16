//! Read a bounded prefix of GGUF metadata. Only the worker decides actual model support.
pub(in crate::model) mod cache;
use std::{io::Read as _, path::Path};

fn prefix(path: &Path) -> Option<Vec<u8>> {
    let (file, _) = crate::model::load::files::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(256 << 10).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

pub(super) fn sparse(path: &Path) -> bool {
    prefix(path).is_some_and(|bytes| experts(&bytes) == Some(true))
}

pub(in crate::model) fn number<const N: usize>(data: &mut &[u8]) -> Option<[u8; N]> {
    data.split_off(..N)?.try_into().ok()
}

pub(in crate::model) fn string<'a>(data: &mut &'a [u8]) -> Option<&'a str> {
    let length = usize::try_from(u64::from_le_bytes(number(data)?)).ok()?;
    std::str::from_utf8(data.split_off(..length)?).ok()
}

pub(in crate::model) fn skip(data: &mut &[u8], kind: u32) -> Option<()> {
    let (kind, count) = if kind == 9 {
        (
            u32::from_le_bytes(number(data)?),
            usize::try_from(u64::from_le_bytes(number(data)?)).ok()?,
        )
    } else {
        (kind, 1)
    };
    let width = match kind {
        0 | 1 | 7 => 1,
        2 | 3 => 2,
        4..=6 => 4,
        10..=12 => 8,
        8 => {
            for _ in 0..count {
                string(data)?;
            }
            return Some(());
        }
        _ => return None,
    };
    data.split_off(..count.checked_mul(width)?)?;
    Some(())
}

fn experts(mut data: &[u8]) -> Option<bool> {
    if &number::<4>(&mut data)? != b"GGUF"
        || !matches!(u32::from_le_bytes(number(&mut data)?), 2 | 3)
    {
        return None;
    }
    let _tensors = number::<8>(&mut data)?;
    let entries = u64::from_le_bytes(number(&mut data)?);
    let (mut arch, mut total, mut used) = (None, None, None);
    for _ in 0..entries {
        let key = string(&mut data)?;
        let kind = u32::from_le_bytes(number(&mut data)?);
        if key == "general.architecture" && kind == 8 {
            arch = Some(string(&mut data)?);
        } else if let Some((prefix, name)) = key.rsplit_once('.')
            && kind == 4
            && matches!(name, "expert_count" | "expert_used_count")
        {
            let value = (prefix, u32::from_le_bytes(number(&mut data)?));
            if name == "expert_count" {
                total = Some(value);
            } else {
                used = Some(value);
            }
        } else {
            skip(&mut data, kind)?;
        }
        if let (Some(a), Some((b, count)), Some((c, active))) = (arch, total, used) {
            return Some(
                a != "deepseek4"
                    && !a.is_empty()
                    && a == b
                    && b == c
                    && active > 0
                    && active < count,
            );
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sparse_metadata_of_the_declared_architecture() {
        let mut data = b"GGUF".to_vec();
        data.extend(3u32.to_le_bytes());
        data.extend(123u64.to_le_bytes());
        data.extend(4u64.to_le_bytes());
        let string = |s: &str| [(s.len() as u64).to_le_bytes().as_slice(), s.as_bytes()].concat();
        data.extend(string("general.architecture"));
        data.extend(8u32.to_le_bytes());
        data.extend(string("qwen"));
        data.extend(string("general.tags"));
        data.extend(9u32.to_le_bytes());
        data.extend(8u32.to_le_bytes());
        data.extend(1u64.to_le_bytes());
        data.extend(string("tag"));
        data.extend(string("qwen.expert_count"));
        data.extend(4u32.to_le_bytes());
        data.extend(256u32.to_le_bytes());
        for (arch, active, expected) in [
            ("qwen", 8u32, true),
            ("qwen", 0, false),
            ("qwen", 256, false),
            ("other", 8, false),
        ] {
            let mut copy = data.clone();
            copy.extend(string(&format!("{arch}.expert_used_count")));
            copy.extend(4u32.to_le_bytes());
            copy.extend(active.to_le_bytes());
            assert_eq!(experts(&copy), Some(expected));
            assert_eq!(experts(&copy[..copy.len() - 1]), None);
        }
    }
}
