---
queue_item: rust-nextest-verify
queue_hash: sha256:259f28b076efb6a9f090ee347c6fb321937ad03459e77abf517685ce4cea7cec
planner: null
date: 2026-11-16
---

### Goal

About 180 of verify's 234 seconds is `cargo test` running 425 test binaries one after another, and every task and every archive pays it. cargo-nextest runs them in parallel, ADR 022 already names it, and cargo-mutants can use it too.

### Context

As of 2026-11-11 (Notion: Rust setup review, November 2026, finding 2):

- `scripts/verify-rust.sh` runs the tests with `cargo test`, corpus tests included, and the mutation check with cargo-mutants on the lines in `OSQ_DIFF`. CI runs the same script.
- cargo-nextest is not installed on the machine that runs `osq watch`, on the server clone or in CI. The script already refuses a cargo other than the pinned toolchain's.
- nextest does not run doctests, and it runs each test in its own process, so tests that share a scratch folder by name must not collide.

### Requirements

- `scripts/verify-rust.sh` runs the tests with cargo-nextest, the ignored corpus tests included, and doctests with `cargo test --doc`; cargo-mutants uses nextest as its test tool.
- A missing or older cargo-nextest fails verify with one line saying how to install the pinned version; CI installs that version.
- The whole suite passes under nextest, and the plan lists every test that had to change because it shared state with another.
- Installing cargo-nextest where `osq watch` and the server run is a human step before approval.

### Non-goals

- cargo-deny.
- Changing what the tests check.
