---
title: osq runs on Rust
depends_on: ["404", "401", "402", "403", "405", "406", "407", "412", "410", "413", "414", "415", "416", "418"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [rust-watch, rust-land]
---
## Goal

The hard switch of 2026-11-21: the `osq` a human and the watcher run becomes the
Rust one. This change gives the Rust program that name, a script that installs it
and turns it back, the settings it needs here, and a guide that says so. The switch
itself is the human steps below. TypeScript stays in the repository as `osq-ts`: it
runs the dashboard until the Rust server exists, and it is the way back.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. `pnpm verify` runs at
archive, for the script, the settings and the guide.

The change was built in a throwaway clone on 2026-12-28: this script passed, and so did `pnpm verify`.
The mutation check found nothing either, but its parallel jobs shared one build folder,
which was found on 2026-12-29 to hide missed mutants. A task may therefore still meet
one; a new case in its own test file is then the way out, as AGENTS.md says.

The switch was then tried on a copy of the project with a real executor, on 415 to
418. A plan was approved and ran; its worker was killed in the middle of the task and
came back by itself; the task died, was retried, archived, waited for a human, and
landed. A second change ran on top of the first meanwhile. The land installed the new
build in 19 seconds, and the watcher restarted on it once the task had ended. The
second change was rejected. The way back and the return were tried with the steps
below, and each program read the other's state.

The trial found one fault: `osq reject` leaves a worktree with a big build folder
behind, which 428 fixes. The change can run without it.

## Non-goals

- Deleting TypeScript code, or porting the commands only it has.
- The server and dashboard in Rust (420 and later).
- Automatic landing, which ADR 031 allows and `[land] default = "manual"` keeps off.
- The planner rules the queue item also asked for. They change a text osq installs in every project, so they are a change of their own, 427.
- `PLANNER.md` and the plan prompt. Their commands have the same names in both programs, and they name no verify of this repository.
- The README. It describes the published npm package, which stays TypeScript.

## Surface

- Changed: the Rust program is named `osq`, not `osq-rs` (command)
- Added: `sh scripts/install-osq.sh`, with `--back` and `--update` (script)
- Added: `osq-ts` (command, on this machine only)

## Decisions

- ADR 001: no TypeScript loader is added; `osq-ts` still reads `osq.config.ts`.
- ADR 004: the OpenSpec validator runs as before.
- ADR 005: its version range is unchanged.
- ADR 010: no validator runs after the switch; see Assumptions.
- ADR 012: a landed build replaces the program, which is the sign a background watcher restarts on.
- ADR 015: `osq mcp` stays in the TypeScript program, as `osq-ts mcp`.
- ADR 018: no steering planner is started; `autoSteer` is off here.
- ADR 019: a tapped planner stays with the TypeScript dashboard.
- ADR 021: autopilot is off here and stays so.
- ADR 022: the binary stays the thin app over the features; only its name changes.
- ADR 023: no file moves between crates.
- ADR 024: the changed requirements keep their tags, and the new test names its scenarios.
- ADR 025: `osq.toml` stays written by hand and tested against `osq.config.ts`. Both programs read and write the same files, which is what makes the way back possible.
- ADR 026: no OpenSpec work.
- ADR 027: the Rust watcher schedules as it says, at most three changes at once.
- ADR 028: no command changes but the program's name in the help.
- ADR 029: `[land] default` and `vcs.afterLand` are keys it already has.
- ADR 030: unchanged.
- ADR 031: a human lands each change here for now, the setting it allows for that.
- ADR 032: everything stays synchronous.
- ADR 033: unchanged.
- ADR 034: the server is not part of this. Its port is the TypeScript one's, so only one of them runs at a time.
- ADR 035: no state moves.

## Assumptions

- **No validator runs after the switch.** Rust osq has none, so a change is judged by its verify, its gates and you. ADR 010's decision on the validator is still open.
- Rust osq does not read `OSQ_HARNESS`, `gates.baselineVerify`, `capabilities.requireGroups`, `notices.rulePaths`, `queue.maxPlanningSessions` or `queue.maxPlanningCost`. `osq.toml` lists them, and none is needed to run a change here.
- `~/.local/bin` comes before pnpm's own folder on your PATH, as it does today.
- The installed `osq-ts` runs this checkout's `dist/`, so `pnpm build` has to have run here. `afterLand` does that at every land.

## Contract

The deltas below hold the contract.

## Human steps

After landing, with no change running (`osq status`):

1. `osq watch --stop`. This stops the TypeScript watcher.
2. `pnpm build && sh scripts/install-osq.sh`, then open a new terminal or run `hash -r`.
3. `osq doctor`, then `osq watch --background`. `osq status` ends with `Watcher: running in the background, ... (rust)`.
4. Only if you use the server clone (`~/server/osq-server`): stop it with `osq-ts server stop`, run `osq watch --background` there, then `osq-ts server start`, which leaves a running watcher alone. `osq-ts server stop` stops both.

The way back, at any time:

1. `osq watch --stop`
2. `sh scripts/install-osq.sh --back`
3. `osq watch --background`

`osq` is then the TypeScript program again and carries on from the same files. To
return to Rust, do the same with `sh scripts/install-osq.sh`.

## Delta

- `specs/rust-cli/spec.md`: MODIFIED Command line result, CLI help, Command dispatch, CLI entry point and Code ownership; ADDED Install script. The spec's Purpose still says `osq-rs`, since a delta cannot change it.
- `specs/rust-config/spec.md`: MODIFIED Own repository config.
- `specs/cli-foundation/spec.md`: MODIFIED Rust guide for agents.

No two tasks share a file.
