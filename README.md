# Generate integer boundary test cases

Generate a deterministic set of input/expected-result cases around comparison cutoffs. Include cutoff, valid neighbors and each end of the declared input domain.

## Input

Each line is `NAME OP CUTOFF MIN MAX`. Operators are `lt`, `le`, `eq`, `ge` and `gt`; all numbers are signed 64-bit integers.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
can_enter 16 false
can_enter 17 false
can_enter 18 true
can_enter 19 true
can_enter 20 true
```

Run the tests with `cargo test --locked`.

## Current scope

The generator consumes declared branch predicates. Coverage search, path constraints and generated Atto test files are future work.

This project covers the scope proposed under `atto-fuzzer.rs`.

## Input limits

Standard input is limited to 1 MiB.

## Seeded corpus generation (experimental)

`cargo run --locked -- --fuzz 42 64 < examples/input.txt`

The generator adds up to 64 random draws per predicate to the existing
boundary cases, deduplicates and sorts each predicate's values, and emits
the declared comparison oracle. SplitMix64 and multiply-high range mapping
are fixed for reproducibility; the mapping has a small distribution bias.
The same input bytes, version, seed and count reproduce the same corpus.
Counts are limited to 4096 per predicate and 65536 total draws; output is
limited to 4 MiB. Duplicates mean fewer unique cases than requested.

This generates integer test data only; it does not execute guest programs,
mutate structured inputs, minimize failures or perform coverage guidance.
