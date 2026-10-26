---
title: Rust osq init scaffolds a project
depends_on: ["338"]
verify: sh scripts/verify-rust.sh
creates:
  - name: rust-init
    group: rust
features:
  reads: [rust-core, rust-config, rust-specs, rust-doctor, rust-cli]
---
## Goal

`osq init` is the first command on a new project: it makes the OpenSpec
folders, writes the config, copies the schema and decisions templates, and
writes the managed blocks of `AGENTS.md`, `PLANNER.md`, `.gitattributes`
and the Claude plan command. Rust has no `init`, so a Rust-only osq could
not start a project. This change adds the `osq-feature-init` crate, its own
capability `rust-init`, which does what TypeScript's `scaffoldProject` does
and prints its lines, writing `osq.toml` in place of `osq.config.ts`
(ADR 025, ADR 029).

To get there without a second copy of anything:

- the managed blocks and their pure placement functions move into rust-core,
  and the doctor reads them from there;
- rust-config reads the `traceability` table, so init writes the same
  traceability blocks TypeScript does;
- rust-specs exports the project rules block it already builds for lint.

## Verify

`sh scripts/verify-rust.sh` runs the format check, clippy and every Rust
test. It proves the core block tables, the traceability settings, the
rendered rules block, the doctor's unchanged lines, init's arguments and
config error, every golden case against the dumps TypeScript's `dist`
printed on the same scratch folders, the `osq.toml` template against
`Config::default()`, and the registry. The watcher also runs cargo-mutants
on the touched lines.

## Non-goals

- `osq setup` and harness configuration, as the brief says.
- A Rust `paths` setting: the decisions folder is `decisions` and the
  OpenSpec root is `openspec`, as in every Rust feature.
- Changing what TypeScript's `init` writes or prints.

## Surface

- Added: `osq-rs init [--refresh-schema]` (command), TypeScript's
  `osq init` in Rust.
- Added: `traceability` (osq.toml table) with `capabilities`, `mode`,
  `focusedTests` and `mutation.command` / `mutation.budgetSeconds`.

## Decisions

- ADR 022: init is its own feature crate on the core, config and specs kernels. It calls no other feature; the blocks it shares with doctor live in core.
- ADR 023: the block texts and their placement are pure functions in core; init's file reads and writes sit in thin orchestrators, and every item has a doc comment.
- ADR 024: every public item ends its doc with `Implements: <capability>/<requirement>`, and each test names `Covers: <capability>/<scenario>`.
- ADR 025: output and files are TypeScript's byte for byte; `osq.toml` replaces `osq.config.ts` as the one intended difference.
- ADR 026: the project rules block comes from the specs kernel, the same text lint compares against.
- ADR 027: no scheduling change.
- ADR 028: `InitFeature` lists one command as data.
- ADR 029: init reads `osq.toml` through `load_config` before writing anything, and the template it writes is pinned to `Config::default()` by a test.
- ADR 030: init appends no event and reacts to none; `run_cli` runs it like every command.

## Assumptions

- The schema and decisions templates are embedded from the repository's `templates/` folder with `include_str!`, so the one copy stays the TypeScript-owned one; a crate outside this workspace could not build. That matches how the Rust binary is built today.
- `.env.example` keeps TypeScript's text byte for byte, even though it mentions `osq.config.ts`.
- Rust reads `traceability.mutation.budgetSeconds` as a positive integer through the shared integer rule; TypeScript also accepts a fraction.
- TypeScript prints `updated  AGENTS.md (refreshed managed block)` on every run, even when nothing changed, and prints no line for `PLANNER.md` or the traceability blocks. Rust prints the same.
- `golden/cases.json` drives both the TypeScript script and the Rust tests. A case's `config` is what TypeScript reads and its `toml` is the same settings for Rust; the goldens print `osq.toml` for the config file.

## Contract

### Requirement: Init scaffold

See `specs/rust-init/spec.md`, `specs/rust-core/spec.md`,
`specs/rust-config/spec.md`, `specs/rust-specs/spec.md`,
`specs/rust-doctor/spec.md` and `specs/rust-cli/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-init/spec.md`: new capability; ADDED "Code ownership", "Init command", "Init scaffold" and "Init config file".
- `specs/rust-core/spec.md`: ADDED "Managed blocks".
- `specs/rust-doctor/spec.md`: MODIFIED "Doctor managed blocks"; the doctor reads core's blocks.
- `specs/rust-config/spec.md`: ADDED "Traceability settings"; MODIFIED "Config file".
- `specs/rust-specs/spec.md`: ADDED "Rendered project rules block".
- `specs/rust-cli/spec.md`: MODIFIED "Feature registry".
- `golden/` holds `cases.json`, `print-goldens.mjs.txt` and one dump per case that TypeScript's `dist` printed. Task 4 copies it to `crates/features/init/tests/fixtures/golden/`.
- No file is shared between tasks. Task 4 depends on tasks 1 to 3.
