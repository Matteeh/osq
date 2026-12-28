---
title: A failed verify is recorded so osq can read it
depends_on: ["416"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-retry, rust-specs, rust-show]
---
## Goal

The second trial of Rust osq, on 2026-12-28, went through every step with
nothing patched. It found two mistakes in how osq records a verify:

1. When a task dies on a verify whose command holds double quotes, osq cannot
   read its own note about the death. The task gets no automatic retry, and
   nothing says why.
2. The archive records how long a check took in milliseconds where TypeScript
   records seconds. `osq show` then prints a check of 49 milliseconds as 49
   seconds.

After this change the note always reads back, and the archive records seconds.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

## Non-goals

- The verify a sync records, which TypeScript writes in milliseconds too.
- Rewriting notes and events that exist.
- The TypeScript osq, whose task verify note has the same quoting mistake.

## Surface

None

## Decisions

- ADR 022: each feature fixes its own records; no feature calls another.
- ADR 023: small edits where the records are written, with one private helper for the seconds.
- ADR 024: each new test names its `Covers:`.
- ADR 025: the note keeps its fields, and the archive's durations now match the unit TypeScript writes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: no command or feature is added.
- ADR 029: no config key is added.
- ADR 030: the retry reaction is unchanged; it now finds the reason it looks for.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: no server work.
- ADR 035: no state is stored elsewhere.

## Assumptions

- A command without quotes or backslashes gives the same note as before, byte for byte.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-run/spec.md`: MODIFIED "Run verdict" (the command as a JSON string; one scenario added) and "Pre-spawn verify" (the same for its note).
- `specs/rust-archive/spec.md`: MODIFIED "Archive verify" (seconds; one scenario added).

The tasks share no file and can run in either order.

On 2026-12-28 this was built in a throwaway clone. Both new tests failed
without the fix and passed with it, the other tests of the run, archive, show
and cli crates passed unchanged, and with the bounds the tasks name no mutant
was missed.
