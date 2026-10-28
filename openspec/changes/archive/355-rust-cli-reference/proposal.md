---
title: The docs site's CLI reference comes from the Rust CLI's own command list
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [rust-plan, rust-approve, rust-run, rust-archive, rust-land, rust-inbox, rust-report, rust-show, rust-lint, rust-doctor, rust-retry, rust-manual, rust-init, cli-foundation]
---
## Goal

The docs site's CLI reference is generated from TypeScript's commander
definitions. When the Rust binary becomes `osq`, the page must come from
the Rust CLI instead, and list exactly what it parses. Today each Rust
`Command` holds only a name, a summary and a usage, so nothing can print
options with descriptions or the help groups.

This change gives `Command` a group, arguments and options, fills them for
all 20 Rust commands, prints them with `osq-rs --help --json`, proves with
a test that the data matches every usage and that each listed option is
accepted, and teaches the docs script to build the page from that JSON
whenever the `osq` on the path prints it. Today's `osq` prints text, so the
page stays as it is until the switch.

## Verify

The verify runs `pnpm verify` and then `sh scripts/verify-rust.sh`, and
fails when either fails: every TypeScript test,
then the core, CLI and feature tests, the format check, clippy and the
mutation check.

## Non-goals

- Hosting rustdoc output on the docs site.
- Changing the docs site's layout or other pages, or the committed page.
- Deriving a command's usage text from its options; the usage stays hand-written and the test keeps the two in step.
- Rust's root help text, which keeps its format.

## Surface

- Added: `osq-rs --help --json` (prints the command list as JSON).
- Added: `CLI_REFERENCE_OUT` (environment variable of `docs/scripts/cli-reference.mjs`, the page's output path).

## Decisions

- ADR 003: no git is involved.
- ADR 006: the docs page is generated, and a test, not a habit, keeps the data and the parsers in step.
- ADR 007: no role environment changes.
- ADR 014: no server change.
- ADR 016: the data sits in each feature's own crate and the JSON in the CLI app.
- ADR 017: no language support changes.
- ADR 022: features still never call each other; the CLI reads their `Command` data.
- ADR 023: each new item is small, named and documented.
- ADR 024: each requirement is tagged on its code and named by its tests.
- ADR 025: no on-disk format changes.
- ADR 026: no specs kernel changes.
- ADR 027: no scheduling changes.
- ADR 028: `Command` gains fields through `Command::new`'s defaults and three builders, so a feature that sets none still builds.
- ADR 029: no config changes.
- ADR 030: no feature events change.
- ADR 031: no loop changes.

## Assumptions

- `run` and `archive` sit in Plumbing, since TypeScript runs them only inside the watcher and has no group for them.
- Descriptions copy TypeScript's `--help` texts, so the page reads the same after the switch.
- The docs script asks the `osq` on the path, not `osq-rs`, so it switches when the Rust binary is installed as `osq`; today's TypeScript `osq --help --json` prints text and keeps today's page.
- The JSON's `version` is the Rust workspace version, `0.0.0` today.
- `docs/` is ungoverned, so task 7 edits the docs script with no delta and no pinned test; its verify runs the script on a fake `osq` instead.
- Tasks 3 to 5 edit feature crates owned by capabilities with no delta here; the data they add is rust-cli "CLI reference table", so lint warns once per file.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Command reference data"; MODIFIED "Feature constructors" (the builders join the constructor list, scenarios kept).
- `specs/rust-cli/spec.md`: ADDED "CLI reference JSON" and "CLI reference table".

No two tasks share a file.
