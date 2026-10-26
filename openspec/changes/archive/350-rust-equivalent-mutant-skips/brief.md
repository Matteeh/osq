---
queue_item: rust-equivalent-mutant-skips
queue_hash: sha256:59f1cadc2a3f359010174999d10f0518d0cc6badf452cec806483ba9960aaa18
planner: null
date: 2026-10-26
---

### Goal

When cargo-mutants reports a mutant no test can tell apart from the original, the executor marks it with one known skip and a written reason, instead of reshaping working code to dodge the gate.

### Context

- The Rust verify fails on any missed mutant in a change's touched lines (`scripts/mutants-rust.sh`, ADR 024), and `.cargo/mutants.toml` is outside every task's scope.
- Executors found `#[cfg_attr(docsrs, mutants::skip)]` on their own. Nothing sets `docsrs` here, so it needs no crate, and cargo-mutants still reads the attribute. There are 5 such skips today (changes 274, 287 and 306). Three have a comment saying why the mutant is equivalent; `crates/features/show/src/status/snapshot.rs` and `crates/features/show/src/archived/section/land/read.rs` have none, and their reasons live only in result files.
- Other executors bent code instead: 247 and 296 (twice) reshaped checks and comparisons, and 326 task 1 gave `reacts_to` an empty `Vec` with spare capacity only so a test could kill the `vec![]` mutant.

### Requirements

- The executor instructions (`AGENTS.md` and the Rust section of `CLAUDE.md`, plus the templates `init` copies, if they carry the Rust rules) say: prefer simplifying the code when that removes the mutant; when the code is already as simple as it gets and the mutant is equivalent, mark the function `#[cfg_attr(docsrs, mutants::skip)]` with a comment directly above it that starts `equivalent mutant:` and says why; never reshape code only to kill a mutant.
- A check run by `sh scripts/verify-rust.sh` fails when any `mutants::skip` in `crates/` lacks an `equivalent mutant:` comment directly above it (doc or line comment), naming each file and line.
- The two existing skips without a reason gain one.
- The check has tests for a skip with a reason, a skip without one, and a crate without skips.

### Non-goals

- Judging whether a reason is true; that stays with human review and, later, the validator.
- Removing 326's spare-capacity workaround; a later change can take it out.
- Listing new skips in `osq land` or `osq show`.
- Moving to the `mutants` crate's own attribute.
