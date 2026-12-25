# Changelog

## [0.1.2] - 2026-12-25

### Documentation

- README: the house shape - Why This Exists, Core Concepts, then Quick start.

## [0.1.1] - 2026-12-25

### Documentation

- README: install instructions, the latest version, and a version history.

## [0.1.0] - 2026-12-25

### Added

- `shake` / `shake_owned` — Fisher-Yates ordering driven by a 32-byte seed
- `fair_index` — a uniform index into `0..n`
- `weighted_shake` — integer-weighted selection with checked total
- `Seed` / `Commitment` — commit-reveal verification of a draw
- `Shaken::verify` — recompute the order and check it against the seed
- `Audit` — a publishable record of what was drawn
- Unbiased bounded integers (Lemire multiply-shift with rejection); no modulo
  bias anywhere in the crate
- SHA-256 in-crate, so the crate has zero dependencies and no `unsafe` code
- 33 tests (23 unit + 8 integration + 2 doctests)
