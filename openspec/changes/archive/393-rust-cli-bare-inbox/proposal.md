---
title: osq-rs with no command shows the inbox
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-inbox, rust-loop, rust-core, cli-foundation]
---
## Goal

TypeScript's `osq` with no command shows what needs the human, and its help
tells a new user to run exactly that first. `osq-rs` with no command prints
the help instead, so the daily entry point differs between the two. After
this change a bare `osq-rs`, and `osq-rs --json`, run the inbox, and the
help carries TypeScript's line.

## Verify

`sh scripts/verify-rust.sh` runs the format check, clippy with pedantic
lints, every Rust test and the mutation check on the lines this change
touches. It proves the bare command line, the new help and that every other
command line still behaves as before.

## Non-goals

- Renaming the binary to `osq`; the switch does that.
- Changing the CLI reference JSON; `--help --json` prints what it prints today.
- A root `--version` option, which TypeScript has and Rust does not.
- Changing the inbox feature or what it prints.

## Surface

- Changed: `osq-rs` with no command runs `inbox` instead of printing the help.
- Added: `osq-rs --json`, which runs `inbox --json`.
- Changed: the top-level help of `osq-rs` gains the line `Run osq with no command first: it shows what needs you.` after its usage line.

## Decisions

- ADR 022: the CLI app holds no workflow; the bare line only picks the command name `inbox`, and the inbox feature does the rest.
- ADR 023: the choice of the bare command is one small named function beside `is_help`.
- ADR 024: `run_cli` keeps its `Implements:` tags, and each new test names its scenario.
- ADR 025: no file or event format changes.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: the inbox is found by its `Command` name in the registry, like any command; the app names no feature type.
- ADR 029: no config changes.
- ADR 030: the bare line goes through `run_command`, so the inbox's events are delivered as for `osq-rs inbox`.
- ADR 031: no loop changes.
- ADR 032: no runtime changes.

## Assumptions

- The help keeps its usage line first and puts TypeScript's line after it, in TypeScript's own order, though the brief says the help "starts with" the line.
- The line says `osq`, not `osq-rs`, so it stays equal to TypeScript's bytes; the switch renames the binary.
- `--json` followed by anything else is not the bare form and gives `unknown command: --json`.

## Contract

The rust-cli delta below holds the contract: "Command line result" sends a
bare command line to the inbox, and "CLI help" gains the line.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-cli/spec.md`: MODIFIED "Command line result" and "CLI help".

One task, so no two tasks share a file.
