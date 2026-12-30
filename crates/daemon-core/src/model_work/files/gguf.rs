//! The metadata at the start of a GGUF file. Pure: the caller reads a bounded prefix.

/// Takes the next `N` bytes of a header.
pub fn number<const N: usize>(data: &mut &[u8]) -> Option<[u8; N]> {
    data.split_off(..N)?.try_into().ok()
}

/// Takes the next string.
pub fn string<'a>(data: &mut &'a [u8]) -> Option<&'a str> {
    let length = usize::try_from(u64::from_le_bytes(number(data)?)).ok()?;
    std::str::from_utf8(data.split_off(..length)?).ok()
}

/// Passes over a value of `kind`.
pub fn skip(data: &mut &[u8], kind: u32) -> Option<()> {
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

/// The tokens to draft in each step, 0 for a known model with no head. `None` when the header does not read or
/// the architecture is not one that was checked.
#[must_use]
pub fn drafts(mut data: &[u8]) -> Option<u8> {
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
}
