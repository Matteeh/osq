---
title: AI clients reach osq through MCP in Rust
depends_on: ["420", "438", "440"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

An AI client such as Claude Desktop can read a project and write a plan
through `osq mcp`. Its tools come from marks on the commands and operations
the features already list, so none is written twice, and none can approve,
land, reject or retry.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

Tried on 2026-12-30 in a copy of the project that already had 438 and 440:
clippy was clean, 1872 of 1873 workspace tests passed, the doc tests passed,
and the mutation check tested 128 mutants and missed none. The one failure was
`archive_replays_living_specs`, because 440's spec deltas were merged into the
copy by hand and so are not in its archive. The built `osq mcp` was also driven
over stdio by a script; no real AI client has been connected to it.

## Non-goals

- MCP over HTTP. It is its own change and needs sign-in before it is public.
- Reaching a configured server. No Rust code can do that yet, for MCP or for any command, so it becomes its own item. `osq-ts mcp` still does it.
- New tools.
- Planning a change that does not exist yet. A human starts one with `osq plan --next`.
- The TypeScript code.

## Surface

- Added: `osq mcp [--cwd <dir>]` (command).
- Changed: `osq plan <id>` on an unapproved change that has a brief writes its `plan-prompt.md` again, as TypeScript does. It was refused.
- Changed: `osq plan <id>` for a change that needs nothing says `needs a plan or steering`.

## Decisions

- ADR 022: the server names no feature; the tools come from marks in core that features set.
- ADR 023: unchanged.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: unchanged; plan files are written as they are today.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: `Command` and `Operation` gain the mark; the `Feature` trait does not change.
- ADR 029: no new key.
- ADR 030: a tool that may write delivers events through the loop kernel, as a command does.
- ADR 031: unchanged.
- ADR 032: only the server crate starts a runtime, and only while `osq mcp` runs.
- ADR 033: unchanged.
- ADR 034: section 6 as written, except that `osq mcp` refuses to run when a server is configured, because no Rust code can reach one yet. Task 7 writes that in the ADR.
- ADR 035: unchanged.

## Assumptions

- The brief asked `osq mcp` to forward to a configured server. This plan refuses to start instead, so a plan never lands in the wrong project.
- `rmcp` 3.17 brings about 25 new crates into the build, which ADR 034 accepted.
- A line that is not JSON is skipped. TypeScript answers it with a parse error, and `rmcp` has no setting for it.
- `list_files` and `read_file` work only on a change that waits for approval, as in TypeScript.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-core/spec.md`: adds "Tools", the marks; "Rust rebuild decisions" lists ADR 034's four new checks.
- `specs/rust-storage/spec.md`: adds "Plan files".
- `specs/rust-plan/spec.md`: adds "Prepare again" and "Plan file operations"; "Steering lookup" names the first.
- `specs/rust-server/spec.md`: adds "Tools", "Tool calls", "MCP server" and "MCP command"; "HTTP server" allows the second runtime. Its text builds on change 440, and that of "Served operations" in `rust-cli` on 438.
- `specs/rust-cli/spec.md`: adds "Registry tools"; "Feature registry", "CLI reference table" and "Served operations" name the new entries.

Tasks 3 and 4 share `crates/features/plan/src/lib.rs`, and tasks 5 and 6 `crates/apps/server/src/lib.rs`: each adds a module.
