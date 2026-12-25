# fair-shake

**Fair, auditable selection.** Shake a list into a reproducible order, and be
able to prove afterwards that the order was fixed in advance.

## Install

```sh
cargo add fair-shake
```

or in Cargo.toml:

```toml
[dependencies]
fair-shake = "0.1.1"
```

Latest release: **0.1.1** — [docs.rs](https://docs.rs/fair-shake) · [source](https://github.com/SuperInstance/fair-shake) · [CHANGELOG](CHANGELOG.md)

## Version history

| Version | Released | What changed |
|---|---|---|
| 0.1.1 | 2026-12-25 | Released 2026-12-25. |
| 0.1.0 | 2026-12-25 | `shake` / `shake_owned` — Fisher-Yates ordering driven by a 32-byte seed `fair_index` — a uniform index into `0..n` |


Most "pick a random one" code is a source of quiet unfairness. `rand % n`
favours the first few indices. A seed published alongside the result invites a
retry. And afterwards, nobody can check what actually happened.

`fair-shake` asks one narrow question — *given a secret seed, what is the
order?* — and answers it three ways:

- **Unbiased.** Every item is equally likely to land anywhere. Bounded
  integers come from Lemire's multiply-shift method with rejection, so there is
  no modulo bias anywhere in the crate.
- **Reproducible.** The same seed always produces the same order.
- **Verifiable.** Publish `SHA-256(seed)` before the draw, publish the seed
  after it, and anybody can re-derive the order and confirm it.

Zero dependencies. No `unsafe` code.

## Why This Exists

Most "pick a random one" code is a source of quiet unfairness. `rand % n`
favours the first few indices, a seed published alongside the result invites a
retry, and afterwards nobody can check what actually happened. `fair-shake`
asks one narrow question — *given a secret seed, what is the order?* — and
answers it three ways: unbiased, reproducible, and verifiable.

## Core Concepts

- **`Seed`** — the secret half of a draw: 32 bytes, or a passphrase hashed
- **`Commitment`** — `SHA-256(seed)`, safe to publish before the draw
- **`Shaken`** — the order, the items in it, and `verify()` to check both
- **`Audit`** — a publishable record: commitment, order, winner
- **`weighted_shake`** — selection in proportion to an integer weight
- **`fair_index`** — one uniform index out of `n`

## Quick start

```rust
use fair_shake::{shake, Seed};

let seed = Seed::from_phrase("the tide goes out at dusk");
let commitment = seed.commit();

let shaken = shake(&["north", "east", "south", "west"], &seed);
let winner = shaken.winner().unwrap();

// Published before the draw; checked after the seed is revealed.
assert!(commitment.verify(&seed));
assert!(shaken.verify(&seed));
assert_eq!(shaken.order().len(), 4);
```

## Weighted selection

Weights are integers, so a weight cannot be misrepresented by a float, and the
total is checked for overflow rather than silently wrapping.

```rust
use fair_shake::{weighted_shake, Seed};

let seed = Seed::from_bytes([1u8; 32]);
let entries = [("common", 90u64), ("rare", 10u64)];

let pick = weighted_shake(&entries, &seed).unwrap().unwrap();
assert!(pick.index < 2);
assert_eq!(pick.total_weight, 100);
```

## Keeping the receipt

```rust
use fair_shake::{shake, Seed};

let seed = Seed::from_bytes([3u8; 32]);
let shaken = shake(&["a", "b", "c"], &seed);

let receipt = shaken.audit().to_text();
// commitment: 4f8b...
// order: 2, 0, 1
// winner: 2
assert!(receipt.contains("commitment: "));
```

## How it works

| Step | Detail |
|---|---|
| Seed | 32 bytes, or a passphrase hashed with SHA-256 |
| Commitment | `SHA-256(seed)` — safe to publish before the draw |
| Stream | SHA-256 in counter mode over the seed |
| Bounded integer | Lemire multiply-shift with rejection — unbiased |
| Order | Fisher-Yates, descending |
| Verification | Recompute the permutation and the commitment, compare both |

## Provenance

Reconstructed in December 2026 from the crate name: no earlier source
survived. The API above is the reconstruction, not a recovery.

## Licence

MIT. See [LICENSE](LICENSE).
