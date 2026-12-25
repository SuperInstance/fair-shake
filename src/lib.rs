//! # fair-shake
//!
//! **Fair, auditable selection.** Shake a list into a reproducible order and
//! be able to prove afterwards that the order was fixed in advance.
//!
//! Most "pick a random one" code is a source of quiet unfairness: `rand % n`
//! favours the first few indices, a seed published with the result invites a
//! retry, and nobody can check afterwards what actually happened.
//!
//! `fair-shake` answers a narrower question — *given a secret seed, what is
//! the order?* — and answers it three ways:
//!
//! - **Unbiased.** Every item is equally likely to land anywhere. Bounded
//!   integers come from Lemire's multiply-shift method with rejection, so there
//!   is no modulo bias anywhere in the crate.
//! - **Reproducible.** The same seed always produces the same order.
//! - **Verifiable.** Publish `SHA-256(seed)` before the draw, publish the seed
//!   after it, and anybody can re-derive the order and confirm it.
//!
//! Zero dependencies, no `unsafe`, `no_std`-friendly core.
//!
//! ## Quick start
//!
//! ```rust
//! use fair_shake::{shake, Seed};
//!
//! let seed = Seed::from_phrase("the tide goes out at dusk");
//! let commitment = seed.commit();
//!
//! let shaken = shake(&["north", "east", "south", "west"], &seed);
//! let winner = shaken.winner().unwrap();
//!
//! // Published before the draw, checked after the seed is revealed.
//! assert!(commitment.verify(&seed));
//! assert!(shaken.verify(&seed));
//! assert_eq!(shaken.order().len(), 4);
//! ```
//!
//! ## Weighted selection
//!
//! Weights are integers, so a weight cannot be misrepresented by a float:
//!
//! ```rust
//! use fair_shake::{weighted_shake, Seed};
//!
//! let seed = Seed::from_bytes([1u8; 32]);
//! let entries = [("common", 90u64), ("rare", 10u64)];
//!
//! let pick = weighted_shake(&entries, &seed).unwrap().unwrap();
//! assert!(pick.index < 2);
//! assert_eq!(pick.total_weight, 100);
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod hash;
mod rng;
mod seed;

use crate::rng::Rng;
use std::fmt;

pub use crate::seed::{Commitment, Seed, SeedError};

/// The outcome of a shake: the items in their new order, plus the commitment
/// that lets anyone re-derive that order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shaken<T> {
    items: Vec<T>,
    order: Vec<usize>,
    commitment: Commitment,
}

impl<T> Shaken<T> {
    /// The item that landed first.
    pub fn winner(&self) -> Option<&T> {
        self.items.first()
    }

    /// The original index of the item that landed first.
    pub fn winner_index(&self) -> Option<usize> {
        self.order.first().copied()
    }

    /// The items, in their shaken order.
    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// The permutation: `order[k]` is the original index of the item now at
    /// position `k`.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// The commitment made to the seed that produced this order.
    pub fn commitment(&self) -> Commitment {
        self.commitment
    }

    /// The items with the original index they came from.
    pub fn ranked(&self) -> impl Iterator<Item = (&T, usize)> + '_ {
        self.items.iter().zip(self.order.iter().copied())
    }

    /// Whether this order really came from the given seed.
    ///
    /// Recomputes the permutation and the commitment and compares both.
    pub fn verify(&self, seed: &Seed) -> bool {
        self.commitment.verify(seed) && permutation(self.order.len(), seed) == self.order
    }

    /// A record of the shake, for publishing or filing.
    pub fn audit(&self) -> Audit {
        Audit {
            commitment: self.commitment.to_hex(),
            order: self.order.clone(),
            winner: self.winner_index(),
        }
    }
}

/// Shake a slice of items into a fair, reproducible order.
///
/// The items are cloned, so the original slice is untouched.
pub fn shake<T: Clone>(items: &[T], seed: &Seed) -> Shaken<T> {
    shake_owned(items.to_vec(), seed)
}

/// Shake a vector of items into a fair, reproducible order, taking ownership.
pub fn shake_owned<T>(items: Vec<T>, seed: &Seed) -> Shaken<T> {
    let order = permutation(items.len(), seed);
    let mut shuffled: Vec<Option<T>> = items.into_iter().map(Some).collect();
    let mut out = Vec::with_capacity(shuffled.len());
    for &index in &order {
        out.push(
            shuffled[index]
                .take()
                .expect("each original index appears once in the permutation"),
        );
    }
    Shaken {
        items: out,
        order,
        commitment: seed.commit(),
    }
}

/// A fair index into `0..n`, or `None` when `n` is zero.
pub fn fair_index(n: usize, seed: &Seed) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let mut rng = Rng::from_seed(seed.bytes());
    Some(rng.below(n as u64) as usize)
}

/// The outcome of a weighted shake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeightedPick {
    /// The index of the item that was picked.
    pub index: usize,
    /// The weight of the item that was picked.
    pub weight: u64,
    /// The total weight of every item considered.
    pub total_weight: u64,
}

/// Why a weighted shake could not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeightError {
    /// There were no items to pick from.
    Empty,
    /// Every item had weight zero.
    ZeroTotal,
    /// The weights add up to more than `u64::MAX`.
    Overflow,
}

impl fmt::Display for WeightError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeightError::Empty => write!(f, "no items to pick from"),
            WeightError::ZeroTotal => write!(f, "every weight is zero"),
            WeightError::Overflow => write!(f, "total weight exceeds u64::MAX"),
        }
    }
}

impl std::error::Error for WeightError {}

/// Pick one item, fairly, in proportion to its integer weight.
///
/// Weights are integers on purpose: a weight of `10u64` means exactly ten
/// parts, and the total is checked for overflow rather than silently wrapping.
pub fn weighted_shake<T>(
    items: &[(T, u64)],
    seed: &Seed,
) -> Result<Option<WeightedPick>, WeightError> {
    if items.is_empty() {
        return Err(WeightError::Empty);
    }
    let mut total: u64 = 0;
    for (_, weight) in items {
        total = total.checked_add(*weight).ok_or(WeightError::Overflow)?;
    }
    if total == 0 {
        return Err(WeightError::ZeroTotal);
    }

    let mut rng = Rng::from_seed(seed.bytes());
    let target = rng.below(total);

    let mut cumulative: u64 = 0;
    for (index, (_, weight)) in items.iter().enumerate() {
        cumulative += weight;
        if target < cumulative {
            return Ok(Some(WeightedPick {
                index,
                weight: *weight,
                total_weight: total,
            }));
        }
    }
    // Unreachable: the target is below the total, so some bucket must hold it.
    Err(WeightError::ZeroTotal)
}

/// A record of a shake: enough to publish, and enough to check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audit {
    commitment: String,
    order: Vec<usize>,
    winner: Option<usize>,
}

impl Audit {
    /// The commitment, as lowercase hex.
    pub fn commitment_hex(&self) -> &str {
        &self.commitment
    }

    /// The permutation that was applied.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// The original index of the item that landed first.
    pub fn winner(&self) -> Option<usize> {
        self.winner
    }

    /// The record as plain text, one field per line.
    pub fn to_text(&self) -> String {
        let order = self
            .order
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let winner = match self.winner {
            Some(index) => index.to_string(),
            None => "none".to_string(),
        };
        format!(
            "commitment: {}\norder: {order}\nwinner: {winner}",
            self.commitment
        )
    }
}

/// Fisher-Yates over the seed, descending.
fn permutation(len: usize, seed: &Seed) -> Vec<usize> {
    let mut order: Vec<usize> = (0..len).collect();
    if len < 2 {
        return order;
    }
    let mut rng = Rng::from_seed(seed.bytes());
    for i in (1..len).rev() {
        let j = rng.below((i + 1) as u64) as usize;
        order.swap(i, j);
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed() -> Seed {
        Seed::from_bytes([5u8; 32])
    }

    #[test]
    fn order_is_a_permutation() {
        let shaken = shake(&[0, 1, 2, 3, 4, 5], &seed());
        let mut sorted = shaken.order().to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn same_seed_same_order() {
        assert_eq!(
            shake(&["a", "b", "c"], &seed()).order(),
            shake(&["a", "b", "c"], &seed()).order()
        );
    }

    #[test]
    fn different_seeds_differ() {
        let a = shake(&[0, 1, 2, 3, 4, 5, 6, 7], &Seed::from_bytes([1u8; 32]))
            .order()
            .to_vec();
        let b = shake(&[0, 1, 2, 3, 4, 5, 6, 7], &Seed::from_bytes([2u8; 32]))
            .order()
            .to_vec();
        assert_ne!(a, b);
    }

    #[test]
    fn empty_input() {
        let shaken = shake::<u8>(&[], &seed());
        assert!(shaken.winner().is_none());
        assert!(shaken.order().is_empty());
        assert!(shaken.verify(&seed()));
    }

    #[test]
    fn verify_rejects_a_different_seed() {
        let shaken = shake(&["a", "b", "c"], &seed());
        assert!(shaken.verify(&seed()));
        assert!(!shaken.verify(&Seed::from_bytes([6u8; 32])));
    }

    #[test]
    fn fair_index_in_range() {
        let seed = seed();
        for _ in 0..500 {
            let index = fair_index(7, &seed).unwrap();
            assert!(index < 7);
        }
        assert!(fair_index(0, &seed).is_none());
    }

    #[test]
    fn weighted_pick_respects_weights() {
        let seed = seed();
        let entries = [("a", 1u64), ("b", 0u64), ("c", 99u64)];
        let pick = weighted_shake(&entries, &seed).unwrap().unwrap();
        assert_ne!(pick.index, 1);
        assert_eq!(pick.total_weight, 100);
    }

    #[test]
    fn weighted_pick_errors() {
        let seed = seed();
        assert_eq!(
            weighted_shake::<&str>(&[], &seed).unwrap_err(),
            WeightError::Empty
        );
        assert_eq!(
            weighted_shake(&[("a", 0u64)], &seed).unwrap_err(),
            WeightError::ZeroTotal
        );
        assert_eq!(
            weighted_shake(&[("a", u64::MAX), ("b", 1u64)], &seed).unwrap_err(),
            WeightError::Overflow
        );
    }

    #[test]
    fn audit_reports_the_draw() {
        let shaken = shake(&["a", "b", "c"], &seed());
        let audit = shaken.audit();
        assert_eq!(audit.commitment_hex(), shaken.commitment().to_hex());
        assert_eq!(audit.order(), shaken.order());
        assert_eq!(audit.winner(), shaken.winner_index());
        let text = audit.to_text();
        assert!(text.contains("commitment: "));
        assert!(text.contains("winner: "));
    }
}
