---
title: "ADR 034 decides how the Rust server is built: one program, three layers, HTTP and MCP on one door"
depends_on: []
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
features:
  reads: [rust-cli, rust-loop, rust-storage, rust-linter, web-inspection, cli-foundation, spec-lint-and-approve]
---
## Goal

The server is built in Rust right after the switch, and every later server
change rests on the same few choices. Before any server code is written, this
change accepts ADR 034, Rust server. It decides:

- one program with three layers: transport (HTTP and MCP), business logic (the
  feature crates) and integration (the kernel crates), with one door between
  transport and logic;
- how a feature gives the server its routes and its MCP tools from one
  definition, and who may use each;
- the foundation for moving osq's state from files in git to a database: all
  state goes through storage from now on, while the move itself gets its own
  ADR;
- `axum` on `tokio` in the server crate only, and `rmcp` for MCP;
- today's `/api` unchanged in the first version, live updates, taps and their
  protection, and the dashboard inside the binary;
- what carries over from ADR 013, 014 and 015;
- how several projects fit the same paths later, and where the program can be
  split into services if that is ever needed.

The ADR text is written in this change folder as `adr/034-rust-server.md`, so
the human reviews the decision itself at approve. The task copies it into
`decisions/`, links it from the index and adds its row to the Rust ADR test.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy and every workspace test, corpus
tests included. The specs kernel's live decisions corpus and the link gates
corpus read `decisions/`, so they prove ADR 034 parses, validates and leaves no
broken link. The `check` runs `tests/rust-adrs.test.ts`, which proves ADR 034
is accepted for group `rust`, names its check, and is linked from the index
exactly once.

## Non-goals

- Any Rust or TypeScript code, and any new dependency. The items ADR 034's
  Enforcement names add them.
- Sign-in, push notifications and a phone app.
- Serving several projects, or splitting the program. The ADR only says how
  each could come later.
- Moving osq's state to a database, or changing any stored format.
- Changing ADR 013, 014 or 015, or the TypeScript server.

## Surface

- Added: ADR 034, Rust server (`decisions/034-rust-server.md`), and its line in `decisions/README.md`.

## Decisions

- ADR 022: the server is the app that ADR places in `crates/apps/server`. The new ADR allows one dependency between apps, the CLI on the server.
- ADR 023: no Rust code changes.
- ADR 024: the new ADR applies to `group:rust` and names `tests/rust-adrs.test.ts` in its `checks`; its Enforcement section names the item that will enforce each other rule.
- ADR 025: files stay the only truth until the ADR on the move replaces that; live updates carry no state.
- ADR 026: the specs kernel's decision corpus validates the new ADR in Rust.
- ADR 027: scheduling does not change; the server only starts commands.
- ADR 028: the new ADR adds the two trait methods section 6 of that ADR left for the server, with defaults, and keeps one trait for every surface.
- ADR 029: the server's limits and allowed hosts come from `osq.toml`; their keys come with their items.
- ADR 030: the server runs commands through `run_command` and writing operations through `run_operation`, so events are delivered the same way.
- ADR 031: a change's own lock decides who writes it, not the server.
- ADR 032: `tokio` stays in the server crate, calls go through `spawn_blocking`, and the loop kernel stays the only user of `notify`.
- ADR 033: autopilot does not change.

## Assumptions

- Approving this change accepts ADR 034 as written in `adr/034-rust-server.md`. Edit that file before approving if any decision should read differently.
- The human decided the modular monolith, the three layers and that MCP counts from the start, and preferred today's `/api` unchanged. The other choices are the planner's: `axum`, `rmcp` and `rust-embed`, the two trait methods, the four access levels, one binary, the order of the later splits, and SQLite before Postgres.
- The human decided on 2026-12-23 that osq's state moves to a database. The plan reads that as state only: the code osq works on stays in git, and whether specs, decisions and plans stay files is left to the next ADR.
- The counts in section 4 were measured on 2026-12-23: tracked files with `git ls-files`, and source files that name `.run` or `.jsonl` with `grep`, tests left out.
- Library versions were read from crates.io on 2026-12-23: `axum` 0.8.9, `rmcp` 3.17.0, `rust-embed` 8.14.0. All build on the workspace's Rust version. Nothing was built with them yet.
- The read model timing, 1.3 to 2.3 seconds, is three `osq query` runs of a release build on 2026-12-23.
- The Enforcement table names eight items that are not queued yet: `rust-server-core`, `rust-storage-door`, `rust-read-model-updates`, `rust-server-documents`, `rust-server-events`, `rust-server-actions`, `rust-mcp` and `rust-server-ui`. MCP over HTTP is a later item without a name.
- ADR 034's `checks` names only `tests/rust-adrs.test.ts`, because a check file must exist when the ADR is accepted.
- Once ADR 034 is in `decisions/`, every Rust change's lint asks for an `ADR 034:` line under Decisions. 405, 406 and 407 are already approved without it.

## Contract

The delta below holds the contract: rust-core "Rust rebuild decisions" with
the ADR 034 row.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (ADR 034 and its row, scenarios kept).

The change folder holds `adr/034-rust-server.md`, which task 1 copies byte for
byte. No file is shared between tasks.
