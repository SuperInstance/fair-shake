//! End-to-end checks of the public API.

use fair_shake::{fair_index, shake, shake_owned, weighted_shake, Seed, SeedError};

#[test]
fn a_draw_can_be_verified_after_the_seed_is_revealed() {
    let seed = Seed::from_phrase("plato engine");
    let commitment = seed.commit();

    let shaken = shake(&["alpha", "beta", "gamma"], &seed);
    assert!(commitment.verify(&seed));
    assert!(shaken.verify(&seed));
}

#[test]
fn the_order_is_stable_across_runs() {
    let seed = Seed::from_bytes([11u8; 32]);
    let first = shake(&[1, 2, 3, 4, 5], &seed).order().to_vec();
    let second = shake(&[1, 2, 3, 4, 5], &seed).order().to_vec();
    assert_eq!(first, second);
}

#[test]
fn owned_and_borrowed_shakes_agree() {
    let seed = Seed::from_bytes([12u8; 32]);
    let borrowed = shake(&["x", "y", "z"], &seed).order().to_vec();
    let owned = shake_owned(vec!["x", "y", "z"], &seed).order().to_vec();
    assert_eq!(borrowed, owned);
}

#[test]
fn every_item_is_reachable_as_winner() {
    let mut winners = std::collections::BTreeSet::new();
    for byte in 0u8..64 {
        let seed = Seed::from_bytes([byte; 32]);
        let shaken = shake(&["a", "b", "c", "d"], &seed);
        winners.insert(shaken.winner_index().unwrap());
    }
    assert_eq!(winners.len(), 4);
}

#[test]
fn a_forged_seed_fails_verification() {
    let seed = Seed::from_bytes([13u8; 32]);
    let shaken = shake(&["a", "b", "c"], &seed);
    let forged = Seed::from_bytes([14u8; 32]);
    assert!(!shaken.verify(&forged));
    assert!(!shaken.commitment().verify(&forged));
}

#[test]
fn weighted_picks_follow_the_weights() {
    let mut heavy = 0;
    for byte in 0u8..40 {
        let seed = Seed::from_bytes([byte; 32]);
        let entries = [("heavy", 1000u64), ("light", 1u64)];
        if weighted_shake(&entries, &seed).unwrap().unwrap().index == 0 {
            heavy += 1;
        }
    }
    assert!(
        heavy > 30,
        "expected the heavy entry to dominate: {heavy}/40"
    );
}

#[test]
fn fair_index_stays_in_range() {
    let seed = Seed::from_bytes([16u8; 32]);
    for _ in 0..200 {
        assert!(fair_index(5, &seed).unwrap() < 5);
    }
}

#[test]
fn seeds_round_trip_through_hex() {
    let seed = Seed::from_bytes([17u8; 32]);
    let parsed = Seed::from_hex(&seed.to_hex()).unwrap();
    assert_eq!(parsed, seed);
    assert!(Seed::from_hex("nothex").is_err());
    assert_eq!(Seed::from_hex("ab").unwrap_err(), SeedError::WrongLength(1));
}
