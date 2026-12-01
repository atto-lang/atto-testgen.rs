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
