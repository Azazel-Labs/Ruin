//! The code a device shows and a viewer gives, on a link that others can reach.

use std::hash::{BuildHasher, Hasher, RandomState};

/// What a code is made of: no letter that reads as a digit or another letter.
const LETTERS: &[u8; 30] = b"23456789ABCDEFGHJKMNPQRSTVWXYZ";
const LENGTH: usize = 6;

/// A code of six letters and digits, in two halves to read out: `K7P-4QX`.
pub(super) fn new_code() -> String {
    // The keys the standard library gives a hash map to keep others from guessing its order come from the system's own
    // random numbers.
    let mut n = RandomState::new().build_hasher().finish();
    let mut code = String::with_capacity(LENGTH + 1);
    for i in 0..LENGTH {
        if i == LENGTH / 2 {
            code.push('-');
        }
        code.push(char::from(LETTERS[(n % LETTERS.len() as u64) as usize]));
        n /= LETTERS.len() as u64;
    }
    code
}

/// Whether `given` is the code `wanted`, however it was typed: in small letters, without the dash.
pub(super) fn same_code(wanted: &str, given: &str) -> bool {
    let bare = |code: &str| -> Vec<u8> {
        code.bytes()
            .filter(u8::is_ascii_alphanumeric)
            .map(|b| b.to_ascii_uppercase())
            .collect()
    };
    let (wanted, given) = (bare(wanted), bare(given));
    // Every letter is looked at, so that how long it takes says nothing.
    let differ = wanted.iter().zip(&given).fold(0, |d, (a, b)| d | (a ^ b));
    wanted.len() == given.len() && differ == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_read_however_its_typed() {
        let code = new_code();
        assert_eq!(code.len(), LENGTH + 1);
        assert_ne!(code, new_code());
        assert!(same_code(&code, &code));
        assert!(same_code("K7P-4QX", " k7p4qx "));
        for wrong in ["K7P-4QY", "K7P-4Q", "K7P-4QXX", ""] {
            assert!(!same_code("K7P-4QX", wrong), "{wrong}");
        }
    }
}
