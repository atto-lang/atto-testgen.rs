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

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Input is a declared integer predicate and domain; output is deterministic boundary cases. Generated Atto test files and actual backend execution are not established. This component does not replace `atto test`; launcher registration remains unqualified.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
