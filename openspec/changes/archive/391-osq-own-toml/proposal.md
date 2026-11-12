---
title: osq's own repository has the osq.toml Rust osq reads, kept equal to osq.config.ts
depends_on: []
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/osq-own-toml.test.ts
features:
  reads: [rust-doctor, rust-core, cli-foundation, spec-lint-and-approve]
---
## Goal

Rust osq reads `osq.toml` (ADR 025, ADR 029), and osq's own repository has
none, so every Rust command here runs on defaults: other timeouts, limits,
banned words and version control settings than the TypeScript watcher uses.
This change commits the file, with every setting of `osq.config.ts` that
rust-config can read, lists the ones it cannot, and adds a test that fails
when the two files disagree, so they cannot drift before the switch.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy and every workspace test, corpus
tests included. The config kernel's new `own_config_corpus.rs` proves Rust
reads the repository's `osq.toml`. The `check` runs
`tests/osq-own-toml.test.ts`, which builds the file's text from
`osq.config.ts` and compares it with the committed file byte for byte.

## Non-goals

- Deleting `osq.config.ts`.
- New rust-config keys. The settings Rust cannot read are listed in the file and below, and none is added here.
- A TOML parser in TypeScript. The test builds the expected text and compares bytes.
- Running `osq-rs doctor` in a test: it starts the harness programs, which a verify may not do (ADR 007).

## Surface

- Added: `osq.toml` at the root of osq's own repository.
- Changed: Rust osq commands run in this repository now use its real settings: version control on with worktrees, `maxConcurrency` 3, the long timeouts, the `skipped` banned word, the pi and validator settings.

## Decisions

- ADR 025: `osq.toml` is written by hand, once; the test builds the expected text only to compare, and nothing generates the file at runtime.
- ADR 029: the file uses only keys rust-config reads, with TypeScript's names; an unknown key would be an error, so the settings Rust cannot read are comments.
- ADR 007: no test starts a harness; `doctor` on this repository is tried by a human after landing.
- ADR 022: no crate changes besides one new test in the config kernel.
- ADR 023: the new Rust test has a doc comment on every item.
- ADR 024: the corpus test names `Covers: rust-config/rust-reads-the-repository-s-file`.
- ADR 026: no spec parsing changes.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 030: no event changes.
- ADR 031: no loop changes.
- ADR 032: no runtime changes.

## Assumptions

- The file's exact text is `files/osq.toml` in this change folder. I loaded that text with the built `osq-rs` in a scratch project: `status` exits 0 and `doctor` prints `[ok] config: loaded (harness: pi)`.
- Settings of `osq.config.ts` that rust-config cannot read, each a candidate queue item: the `OSQ_HARNESS` override of `harness`, `gates.baselineVerify`, `gates.formatCommand`, `capabilities.requireGroups`, `opencode.model`, `opencode.variant`, `notices.rulePaths`, `queue.maxPlanningSessions` and `queue.maxPlanningCost`.
- Once this lands, a Rust command run in this repository turns version control on, so `osq-rs approve` makes a worktree and `osq-rs watch` runs changes in worktrees, as the TypeScript watcher does. Do not run both watchers on this repository at once.
- TypeScript osq does not read `osq.toml`, and no Rust corpus test reads the repository's config today, so no existing test changes.
- A setting added to `osq.config.ts` later fails the test until it is added to the test's table or to its list of unread settings. That is the intended friction until the switch.
- This repository's ADRs deny nothing the file names, and the file holds no secret.

## Contract

The delta below holds the contract: rust-config "Own repository config"
(added) and "Code ownership" (modified: rust-config also owns `osq.toml`
and its test).

## Human steps

### Before approval

None

### After landing

- Run `osq-rs doctor` and `osq-rs status` in the repository and read the result; `doctor` should report `[ok] config: loaded (harness: pi)`.
- Decide which of the unread settings listed under Assumptions become queue items.

## Delta

- `specs/rust-config/spec.md`: ADDED "Own repository config"; MODIFIED "Code ownership".

Two tasks, and no file is shared between them. `files/osq.toml` in this
change folder is the text task 1 copies to the root.
