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
## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Input is a declared integer predicate and domain; output is deterministic boundary cases. Generated Atto test files and actual backend execution are not established. This component does not replace `atto test`; launcher registration remains unqualified.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang automated test generation CLI.

### Responsibilities

Generate boundary, property and contract-driven tests.

### Command-line interface

Target launcher interface:

```bash
atto testgen --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-testgen.rs |
| Language | Rust |
| Category | test-generation |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, test-generation |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
