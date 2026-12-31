---
title: Planning reaches state through storage
depends_on: ["466", "471"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The plan feature asks the storage kernel for what osq recorded about a change and
writes its records and events through it. It no longer names their files. This is
part of step 1 of ADR 035 section 6, which lets a database take the place of the
files.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

Both tasks were tried in a copy of main on 2026-12-31: clippy is clean for the
workspace, and all tests of the plan feature and the linter pass unchanged.

## Non-goals

- A database, or a new stored format.
- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- Any change to the bytes osq writes or prints.

## Surface

None

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: the door is in the storage kernel, which features may use.
- ADR 017: no language is touched.
- ADR 022: no crate gains a dependency.
- ADR 023: no public item changes.
- ADR 024: each new test and function carries its link line.
- ADR 025: no file changes its place or format.
- ADR 026: no parser changes.
- ADR 027: scheduling is not touched.
- ADR 028: no command is added.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: no async code is added.
- ADR 033: autopilot keeps its rules.
- ADR 034: section 4 asks that only storage knows osq's state, and the plan feature now follows it.
- ADR 035: this is part of step 1 of section 6.

## Assumptions

- The logs of a planner run stay files, as ADR 035 section 2 says for logs, so `log_folder` gives their folder.
- The error for an event that cannot be written may name the file in other words. No spec names that text.

## Contract

The exact text is in the delta specs.

## Human steps

None

## Delta

- `rust-plan`: "Plan run worker" and "Queue approve" name the storage calls.
- `rust-linter`: the plan feature has no state name left.

No two tasks share a file.
