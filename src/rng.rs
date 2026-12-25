//! Deterministic byte stream driven by a 32-byte seed.
//!
//! The stream is SHA-256 in counter mode: block *i* is
//! `SHA-256(SHA-256(seed) || i)`. Bounded integers are produced with Lemire's
//! multiply-shift method plus rejection, so no value is more likely than any
//! other — the classic modulo bias of `rand % n` is absent by construction.

use crate::hash::sha256;

/// A deterministic stream of bytes.
pub struct Rng {
    key: [u8; 32],
    counter: u64,
    block: [u8; 32],
    offset: usize,
}

impl Rng {
    /// Start a stream from a 32-byte seed.
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        Self {
            key: sha256(seed),
            counter: 0,
            block: [0u8; 32],
            offset: 32,
        }
    }

    fn refill(&mut self) {
        let mut input = [0u8; 40];
        input[..32].copy_from_slice(&self.key);
        input[32..].copy_from_slice(&self.counter.to_be_bytes());
        self.block = sha256(&input);
        self.counter = self.counter.wrapping_add(1);
        self.offset = 0;
    }

    /// The next 64 bits of the stream.
    pub fn next_u64(&mut self) -> u64 {
        if self.offset + 8 > 32 {
            self.refill();
        }
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&self.block[self.offset..self.offset + 8]);
        self.offset += 8;
        u64::from_le_bytes(bytes)
    }

    /// A uniform value in `0..n`, with no modulo bias.
    ///
    /// # Panics
    ///
    /// Panics if `n` is zero.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0, "n must be greater than zero");
        if n.is_power_of_two() {
            return self.next_u64() & (n - 1);
        }

        // Lemire: multiply a 64-bit draw by n in 128 bits and take the high
        // half. The low half being below n is the rejection signal.
        let mut x = self.next_u64();
        let mut product = u128::from(x) * u128::from(n);
        let mut low = product as u64;
        if low < n {
            let threshold = n.wrapping_neg() % n;
            while low < threshold {
                x = self.next_u64();
                product = u128::from(x) * u128::from(n);
                low = product as u64;
            }
        }
        (product >> 64) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_stream() {
        let seed = [7u8; 32];
        let mut a = Rng::from_seed(&seed);
        let mut b = Rng::from_seed(&seed);
        for _ in 0..64 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seed_different_stream() {
        let mut a = Rng::from_seed(&[1u8; 32]);
        let mut b = Rng::from_seed(&[2u8; 32]);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn below_respects_bound() {
        let mut rng = Rng::from_seed(&[3u8; 32]);
        for n in [1u64, 2, 3, 7, 1000] {
            for _ in 0..200 {
                assert!(rng.below(n) < n);
            }
        }
    }

    #[test]
    fn below_is_close_to_uniform() {
        // Chi-square-ish sanity: counts over 16 buckets should all be hit.
        let mut rng = Rng::from_seed(&[9u8; 32]);
        let mut counts = [0u32; 16];
        for _ in 0..16_000 {
            counts[rng.below(16) as usize] += 1;
        }
        for count in counts {
            assert!(count > 800 && count < 1200, "bucket skew: {counts:?}");
        }
    }
}
