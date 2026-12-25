//! Seeds and commitments.
//!
//! A *seed* is the secret half of a draw. A *commitment* is
//! `SHA-256(seed)`: publishing the commitment first, and the seed after the
//! draw, lets anybody confirm the draw was fixed in advance without revealing
//! the seed while the draw was still open.

use crate::hash::{from_hex, sha256, to_hex};
use std::fmt;

/// A secret 32-byte draw seed.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed([u8; 32]);

impl Seed {
    /// Wrap 32 raw bytes as a seed.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Parse a 64-character hex string.
    pub fn from_hex(text: &str) -> Result<Self, SeedError> {
        let bytes = from_hex(text).ok_or(SeedError::NotHex)?;
        if bytes.len() != 32 {
            return Err(SeedError::WrongLength(bytes.len()));
        }
        let mut out = [0u8; 32];
        out.copy_from_slice(&bytes);
        Ok(Self(out))
    }

    /// Derive a seed from a passphrase by hashing it.
    ///
    /// Convenience for callers who want a draw to be reproducible from a
    /// phrase rather than from 32 bytes of entropy.
    pub fn from_phrase(phrase: &str) -> Self {
        Self(sha256(phrase.as_bytes()))
    }

    /// The raw bytes of the seed.
    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The seed as lowercase hex.
    pub fn to_hex(&self) -> String {
        to_hex(&self.0)
    }

    /// The commitment to this seed: `SHA-256(seed)`.
    pub fn commit(&self) -> Commitment {
        Commitment(sha256(&self.0))
    }
}

impl fmt::Debug for Seed {
    /// Prints the commitment, never the seed.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Seed(commitment {})", self.commit().to_hex())
    }
}

/// A published promise that a draw was fixed before it ran.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Commitment([u8; 32]);

impl Commitment {
    /// Whether this commitment was made from the given seed.
    pub fn verify(&self, seed: &Seed) -> bool {
        self.0 == seed.commit().0
    }

    /// The commitment as lowercase hex.
    pub fn to_hex(&self) -> String {
        to_hex(&self.0)
    }
}

impl fmt::Debug for Commitment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Commitment({})", self.to_hex())
    }
}

/// Why a seed could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// The text was not valid hex.
    NotHex,
    /// The hex decoded to the wrong number of bytes.
    WrongLength(usize),
}

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeedError::NotHex => write!(f, "seed is not valid hex"),
            SeedError::WrongLength(n) => {
                write!(f, "seed must be 32 bytes (64 hex characters), got {n}")
            }
        }
    }
}

impl std::error::Error for SeedError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commitment_verifies_only_for_its_own_seed() {
        let seed = Seed::from_bytes([42u8; 32]);
        let other = Seed::from_bytes([43u8; 32]);
        assert!(seed.commit().verify(&seed));
        assert!(!seed.commit().verify(&other));
    }

    #[test]
    fn debug_never_leaks_the_seed() {
        let seed = Seed::from_bytes([7u8; 32]);
        let shown = format!("{seed:?}");
        assert!(!shown.contains(&seed.to_hex()));
        assert!(shown.contains(&seed.commit().to_hex()));
    }

    #[test]
    fn hex_round_trip() {
        let seed = Seed::from_bytes([9u8; 32]);
        assert_eq!(Seed::from_hex(&seed.to_hex()).unwrap(), seed);
    }

    #[test]
    fn hex_errors() {
        assert_eq!(Seed::from_hex("zz").unwrap_err(), SeedError::NotHex);
        assert_eq!(Seed::from_hex("00").unwrap_err(), SeedError::WrongLength(1));
    }

    #[test]
    fn phrase_is_deterministic() {
        assert_eq!(Seed::from_phrase("plato"), Seed::from_phrase("plato"));
        assert_ne!(Seed::from_phrase("plato"), Seed::from_phrase("platos"));
    }
}
