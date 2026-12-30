//! A password that nobody guesses, for a person who does not want to think of one.
#[cfg(test)]
mod tests;

use rustix::rand::{GetRandomFlags, getrandom};
use zeroize::Zeroizing;

use crate::Result;

/// Without i, l, o, 0 and 1, which look like one another. Only small letters, for a phone.
const SIGNS: &[u8; 31] = b"abcdefghjkmnpqrstuvwxyz23456789";
const GROUPS: usize = 4;
const IN_GROUP: usize = 4;

pub fn suggest() -> Result<Zeroizing<String>> {
    let mut password = Zeroizing::new(String::with_capacity(GROUPS * (IN_GROUP + 1)));
    let mut signs = 0;
    while signs < GROUPS * IN_GROUP {
        let mut byte = Zeroizing::new([0_u8]);
        let got = getrandom(&mut *byte, GetRandomFlags::empty()).map_err(std::io::Error::from)?;
        let Some(sign) = sign(byte[0]).filter(|_| got == 1) else {
            continue;
        };
        if signs > 0 && signs % IN_GROUP == 0 {
            password.push('-');
        }
        password.push(sign);
        signs += 1;
    }
    Ok(password)
}

/// `None` for the bytes after the last whole round, which would make the first signs more frequent.
fn sign(byte: u8) -> Option<char> {
    let fair = 256 / SIGNS.len() * SIGNS.len();
    let number = usize::from(byte);
    (number < fair).then(|| SIGNS[number % SIGNS.len()].into())
}
