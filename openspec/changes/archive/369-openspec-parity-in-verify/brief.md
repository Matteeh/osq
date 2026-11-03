---
queue_item: openspec-parity-in-verify
queue_hash: sha256:29fba87a4f07b4162c7abed5c1c072e121bc7f622ae6c71dc66b8c212e39c9be
planner: null
date: 2026-11-03
---

### Goal

A specs-kernel change that breaks parity with OpenSpec passes osq's verify today and fails only in GitHub CI after a push. Verify runs the parity tests for exactly the changes that can break it.

### Context

As of 2026-10-26:

- Parity is `openspec_validate_parity_corpus` and `openspec_archive_parity_corpus` in `crates/kernel/specs`, behind the cargo feature `parity`; only the `parity` job in `.github/workflows/rust.yml` runs them.
- `scripts/verify-rust.sh` reads `OSQ_DIFF` for the mutation check; with no diff it prints a reason and goes on.
- The pinned OpenSpec is `node_modules/.bin/openspec` in the checkout and the server clone. Roadmap row "OpenSpec parity runs locally, not only in CI" weighs the options.

### Requirements

- `sh scripts/verify-rust.sh` runs the parity clippy and tests, as the CI job does, when `OSQ_DIFF` names a file under `crates/kernel/specs/`, and fails when they fail.
- When the pinned OpenSpec is missing, it fails with a line saying how to install it, since a skipped parity check is what this item removes.
- Otherwise it prints one line saying parity was not run and why.
- Tests drive the script with a fake diff and a fake openspec.

### Non-goals

- The weekly run against the latest OpenSpec; CI keeps it.
- Running parity on every Rust change.
