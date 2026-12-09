use std::sync::LazyLock;

use sqids::Sqids;

/// A shuffled alphabet, without the characters that look alike: `0`, `O`, `I`, and `l`.
/// Changing it breaks every existing link.
const ALPHABET: &str = "kR7mXw4TzqLb9NdYhV2sPfGc6JtEu3ZaQxWi8BnKyFrM5gCpSjD1oHvAUe";

const MIN_LENGTH: u8 = 6;

static SQIDS: LazyLock<Sqids> = LazyLock::new(|| {
    Sqids::builder()
        .alphabet(ALPHABET.chars().collect())
        .min_length(MIN_LENGTH)
        .build()
        .expect("the share ID alphabet has distinct ASCII characters")
});

/// Encodes a share's number for its link.
///
/// This is for looks, not for secrecy: anyone can decode it. Reading a share takes its token.
pub fn encode(id: u64) -> laravel::Result<String> {
    Ok(SQIDS.encode(&[id])?)
}

/// Decodes a share's number, accepting only the exact text that [`encode`] returns for it.
pub fn decode(encoded: &str) -> Option<u64> {
    let &[id] = SQIDS.decode(encoded).as_slice() else {
        return None;
    };

    (SQIDS.encode(&[id]).ok()? == encoded).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_short_and_round_trip() {
        for id in [1, 2, 1_000, 1_000_000, u64::from(u32::MAX)] {
            let encoded = encode(id).unwrap();

            assert!((6..=8).contains(&encoded.len()), "{id} is {encoded}");
            assert_eq!(decode(&encoded), Some(id));
        }
    }

    #[test]
    fn other_text_is_not_an_id() {
        let two_numbers = SQIDS.encode(&[1, 2]).unwrap();

        for text in ["", "a", "0OIl", "../../up", &two_numbers] {
            assert_eq!(decode(text), None, "{text:?}");
        }
    }
}
