---
title: Executors mark equivalent mutants with a reasoned skip instead of bending code
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-linter, rust-core]
---
## Goal

The Rust verify fails on any missed mutant in a change's lines. When the
mutant is equivalent, so no test can tell it from the original, executors
have either reshaped working code to dodge it (247, 296, 326) or added
`#[cfg_attr(docsrs, mutants::skip)]` with a reason that sometimes lives only
in a result file. This change makes the skip the one sanctioned way out, and
makes its reason part of the code: a skip needs a comment directly above it
starting `equivalent mutant:`, and `sh scripts/verify-rust.sh` fails on one
without it.

## Verify

`sh scripts/verify-rust.sh` runs every Rust test, the corpus tests included.
It proves the scanner's table of skips and reasons, the workspace scan, and
that every skip in this repository's runtime code carries a reason.

## Non-goals

- Judging whether a reason is true; that stays with human review and, later, the validator.
- Removing 326's spare-capacity workaround.
- Listing new skips in `osq land` or `osq show`.
- Moving to the `mutants` crate's own attribute.
- Changing `templates/`: no template carries the Rust rules.

## Surface

- Added: the `equivalent mutant:` comment rule for `mutants::skip` in the Rust executor instructions (`AGENTS.md`).

## Decisions

- ADR 022: the scan is a pure function in the linter kernel next to the Node-spawn scan, reached by a corpus test; no feature changes.
- ADR 023: each item has a doc comment and the scan is small named functions.
- ADR 024: the mutation gate stays as it is; a skip is allowed only with a written reason, and the new code carries `Implements:` and `Covers:` tags.
- ADR 025: no TypeScript counterpart exists; the rule is Rust-only.
- ADR 026: the scan reads Rust source, not specs, so the specs kernel is not involved.
- ADR 027: no scheduling change.
- ADR 028: no feature or command changes.
- ADR 029: no config key; the prefix `equivalent mutant:` is fixed in the rule, like the Node program names.
- ADR 030: no event is appended or read.

## Assumptions

- There are six skips today, not the brief's five: two in the lint crate, three in the show crate and one in core. None starts its comment with `equivalent mutant:`, so task 2 rewords the four that give a reason and writes one for the two that do not.
- `stop_after` in `crates/features/show/src/archived/section/land/read.rs` is equivalent because no event line is both a sync and a stop (287's result). The reason for `fallback` in `crates/features/show/src/status/snapshot.rs` was never written; task 2 finds it with cargo-mutants, or removes the skip when nothing is missed without it.
- Task 2 edits comments only in files that rust-lint, rust-show and rust-core own, and `AGENTS.md`, which cli-foundation owns; none of their requirements change, so they get no delta, and lint warns about each file.
- Only runtime code under each member's `src/` is scanned, as the Node-spawn scan does; cargo-mutants mutates nothing else.

## Contract

### Requirement: Mutant skips name reasons

See `specs/rust-linter/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-linter/spec.md`: ADDED "Mutant skips", "Workspace mutant skips" and "Mutant skips name reasons".
- No file is shared between tasks.
