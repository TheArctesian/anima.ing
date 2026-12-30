//! MD4 (RFC 1320), only because NTLM defines the key of a password with it. It protects nothing.
use zeroize::Zeroize as _;

const START: [u32; 4] = [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];

/// The constant, the shifts and the order of the words of each round.
const ROUNDS: [(u32, [u32; 4], [usize; 16]); 3] = [
    (
        0,
        [3, 7, 11, 19],
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    ),
    (
        0x5a82_7999,
        [3, 5, 9, 13],
        [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15],
    ),
    (
        0x6ed9_eba1,
        [3, 9, 11, 15],
        [0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15],
    ),
];

pub fn sum(text: &[u8]) -> [u8; 16] {
    let mut state = START;
    let mut padded = text.to_vec();
    padded.push(0x80);
    padded.resize(padded.len().next_multiple_of(64), 0);
    if padded.len() - text.len() < 9 {
        padded.resize(padded.len() + 64, 0);
    }
    let end = padded.len() - 8;
    padded[end..].copy_from_slice(&(text.len() as u64 * 8).to_le_bytes());
    for block in padded.as_chunks::<64>().0 {
        add(&mut state, block);
    }
    padded.zeroize();
    let mut sum = [0; 16];
    for (bytes, word) in sum.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *bytes = word.to_le_bytes();
    }
    sum
}

fn add(state: &mut [u32; 4], block: &[u8; 64]) {
    let word = |at: usize| u32::from_le_bytes(block.as_chunks::<4>().0[at]);
    let [mut a, mut b, mut c, mut d] = *state;
    for (round, (constant, shifts, order)) in ROUNDS.iter().enumerate() {
        for (step, at) in order.iter().enumerate() {
            let mixed = match round {
                0 => (b & c) | (!b & d),
                1 => (b & c) | (b & d) | (c & d),
                _ => b ^ c ^ d,
            };
            let next = a.wrapping_add(mixed).wrapping_add(word(*at));
            let next = next.wrapping_add(*constant).rotate_left(shifts[step % 4]);
            (a, d, c, b) = (d, c, b, next);
        }
    }
    for (old, new) in state.iter_mut().zip([a, b, c, d]) {
        *old = old.wrapping_add(new);
    }
}

#[cfg(test)]
mod tests {
    use super::sum;

    fn hex(text: &str) -> String {
        format!("{:032x}", u128::from_be_bytes(sum(text.as_bytes())))
    }

    /// RFC 1320, A.5. The lengths fall on both sides of the end of a block.
    #[test]
    fn the_sums_of_the_standard_are_right() {
        let letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
        assert_eq!(hex(""), "31d6cfe0d16ae931b73c59d7e0c089c0");
        assert_eq!(hex("abc"), "a448017aaf21d8525fc10ae87aa6729d");
        assert_eq!(hex("message digest"), "d9130a8164549fe818874806e1c7014b");
        assert_eq!(hex(letters), "043f8582f241db351ce627e153e7f0e4");
        assert_eq!(
            hex(&"1234567890".repeat(8)),
            "e33b4ddc9c38f2199c3e7b164fcc0536"
        );
    }
}
