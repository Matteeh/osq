---
title: Rust tests leave no never-ending sleep behind, and doctor's tests ignore the machine's processes
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-harnesses, watcher-and-harness]
---
## Goal

Every `sh scripts/verify-rust.sh` run left two processes behind that never
end: the land timeout tests set `core.fsmonitor` to `sleep 30`, git runs the
hook as `sleep 30 2 <token>`, GNU `sleep` adds its arguments, and the vcs
kernel's timeout killed git but not the hook. Once 45 minutes old they made
`doctor_change_lines` fail, which stopped 357's run, 357's land, 359's
archive and 363's run on 2026-10-27 until a human killed 40 processes.

The vcs kernel now kills a timed-out git's whole process group, which also
fixes the same leak for a real slow hook. The land tests use a hook that
ignores git's arguments and prove it ended, the bounded-children check names
the bare `sleep` hook, and doctor's tests other than the stray tests drop
doctor's stray line before they compare.

## Verify

`sh scripts/verify-rust.sh`: the format check, clippy, every test including
the corpus tests, and the mutation check on the touched lines. It proves the
group kill, the land hook ending, the new form with a clean workspace, and
the doctor tests' helper.

## Non-goals

- Killing strays automatically; doctor and inbox only report them.
- TypeScript's git runner and TypeScript's bounded-children check.
- Inbox tests: no inbox test has failed on a machine stray.

## Surface

None

## Decisions

- ADR 003: git runs only inside osq's vcs kernel, as before; agents still run none.
- ADR 006: the bounded-children check is a gate in verify, so the leak blocks a change instead of relying on planners.
- ADR 007: verify's environment is unchanged.
- ADR 014: no server change.
- ADR 016: each fix sits in the slice that owns the file.
- ADR 017: the new form is a text scan of Rust test files, like the five others.
- ADR 022: the vcs kernel, land, linter and doctor crates each change only themselves.
- ADR 023: the group kill is one small named step in `run.rs`.
- ADR 024: each requirement is tagged on its code and named by its tests.
- ADR 025: no on-disk format changes.
- ADR 026: no specs kernel changes.
- ADR 027: no scheduling changes.
- ADR 028: no feature shape changes.
- ADR 029: the limits still come from `Timeouts`; no new key.
- ADR 030: no feature events change.
- ADR 031: no loop changes.

## Assumptions

- Git started in its own process group no longer gets the terminal's Ctrl-C directly; osq's own exit still ends it within its limit, as verify commands already run.
- `kill -KILL -- -<pid>` is how the harnesses kernel stops a group, so the vcs kernel gains no dependency.
- TypeScript's bounded-children requirement keeps its five forms; it reads TypeScript tests, which set no `core.fsmonitor`.
- Dropping only a last `[warn] stray-processes: ` line keeps every other doctor assertion exact; doctor always prints that line last.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-vcs/spec.md`: ADDED "Git process group".
- `specs/rust-land/spec.md`: MODIFIED "Land git limits" (the hook value and the pid check).
- `specs/rust-linter/spec.md`: MODIFIED "Unbounded test children" (the sixth form and its rows).
- `specs/rust-doctor/spec.md`: ADDED "Doctor tests ignore strays".

No two tasks share a file.
