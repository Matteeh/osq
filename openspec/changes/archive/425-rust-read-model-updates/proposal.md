---
title: The history database is updated from what changed, not rebuilt on every query
depends_on: ["422"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [cli-foundation, spec-lint-and-approve]
---
## Goal

Every history query rebuilds the whole read model first. On this repository's 411
archived changes that takes 1.1 to 1.3 seconds and grows with each change, which is
too slow for a page in a browser. This change makes a build keep the rows of every
change whose files are as they were, so the server and `osq query` both pay only for
what changed.

Storage finds out by itself what changed, by comparing each file's size and time with
the last build. No caller has to name the changes, so a missed file event cannot leave
old rows behind.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the corpus
tests, and the mutation check on the changed lines. `pnpm verify` runs once as the
change's `check`, because task 2 edits a TypeScript test.

Task 1 was built in a throwaway clone on 2026-12-28, on top of 422. The tests of
storage and report passed, those against TypeScript's output unchanged.
The mutation check found nothing either, but its parallel jobs shared one build folder,
which was found on 2026-12-29 to hide missed mutants. A task may therefore still meet
one; a new case in its own test file is then the way out, as AGENTS.md says.

Times with a release build on a copy
of this repository's archive, 411 changes in about 13,000 files:

| Build | Time |
|---|---|
| Nothing to start from | 1.10 s |
| Nothing changed | 0.06 s |
| One change changed | 0.09 to 0.15 s |

## Non-goals

- Making the database the truth (ADR 035).
- Changing what `osq query` returns, row order included.
- Watching files. The server gets that with `rust-server-events`.

## Surface

- Added: `.osq/read-model.sqlite.lock` (cache file, ignored by git like the rest of the folder)

## Decisions

- ADR 022: the read model stays a cache that may be deleted at any time.
- ADR 023: comparing files and keeping rows get a file each in storage's `model/`.
- ADR 024: the new requirement has its `Implements:`, and each new test its `Covers:`.
- ADR 025: no state file changes. Two tables of the cache say what it was built from, and a query cannot read them.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: the `query` command keeps its name, arguments and output.
- ADR 029: no config key is added.
- ADR 030: unchanged. A build makes no event.
- ADR 031: unchanged. The new lock guards one cache file and has nothing to do with a change's lock.
- ADR 032: everything stays synchronous.
- ADR 033: unchanged.
- ADR 034: this is the row "History documents come from a read model that is updated and not rebuilt" of its table, and the property test joins its `checks`.
- Departs from ADR 034: section 4 says the server updates the changes the watcher names. Storage finds them itself instead, which also covers `osq query` and a missed event. Task 2 changes those sentences.
- ADR 035: a build is still one call to storage, so the later move to the database replaces it in one place.

## Assumptions

- A file with the same size and the same modification time holds the same content. A file written less than two seconds before a build is not trusted yet, and its change is read again at the next one.
- A program that sets a file's time back after changing it without changing its size would be missed. Deleting `.osq/` repairs that.
- Another osq binary builds the model anew, because a new version may turn the same files into other rows. So the first query after an update of osq takes the full time.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: ADDED Read model updates.
- `specs/rust-core/spec.md`: MODIFIED Rust rebuild decisions, on top of 422's text: one more check for ADR 034.

No two tasks share a file.
