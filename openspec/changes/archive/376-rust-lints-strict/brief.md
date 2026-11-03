---
planner: null
date: 2026-11-03
---

### Goal

osq's Rust lints are strict, but an agent can still write `.unwrap()`, put a reasonless `#[allow(dead_code)]` on a module, leave a `dbg!` or `todo!`, or write a doc link that points nowhere, and verify stays green. Deny those lints and add a rustdoc check, after fixing every current hit.

### Context

As of 2026-11-03:

- Tier 1 of the 2026-11-03 lint audit, item `rust-lints-google` of the Google Rust guidelines report. First planned on a branch as PR 16 (change 348 on base 7015dd2f), which went stale against main: id taken, five hit files unscoped, ADR 031 and 032 not named.
- `[workspace.lints]` in the root `Cargo.toml` and `clippy.toml` hold the lint table (ADR 023).

### Requirements

- `[workspace.lints.clippy]` denies `unwrap_used`, `allow_attributes_without_reason`, `dbg_macro`, `todo`, `unimplemented`, `print_stdout`, `print_stderr` and `string_add`; `clippy.toml` sets `allow-unwrap-in-tests = true`.
- `scripts/verify-rust.sh` runs `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` between clippy and the tests.
- Every current hit is fixed first, one crate per task, without `#[allow]` or `#[expect]` for the new lints.
- ADR 023 gains a dated amendment.

### Non-goals

- `expect_used`, `indexing_slicing`, `panic`, nursery, `allow_attributes`, and the audit's Tier 2 and 3.
- TypeScript lint settings.
