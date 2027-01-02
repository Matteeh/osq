---
title: osq plans and builds with Claude Code
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-runners]
---
## Goal

A person who starts a new project on the server wants to press Start planning
with a strong model. The Rust osq can start pi and opencode for tasks, and only
pi for plans. With Claude as the planner, the dashboard shows no button and
gives no reason.

This change adds Claude Code to the Rust osq, as TypeScript's adapter runs it,
and lets every role use every harness osq can start: the coder, the planner and
autopilot. Which harnesses those are is said in one place.

On 2027-01-02 an empty test project was planned by Sonnet, built by Haiku and
checked by osq with this code, from the button to the archived change.

It also removes a stray line, `kill: (-123): No such process`, that osq printed
after almost every program it ran.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines. The tests use a captured run and fake programs, so they need no
model, key or network.

## Non-goals

- codex and agy in Rust.
- A validator. No Rust feature runs one yet.
- A version check before a run. `osq doctor` checks the program and version.
- Writing opencode's agent files for a new project.
- The same stray line from git calls that time out, which the vcs kernel stops itself.

## Surface

- Changed: `[executor]` and `[planner]` in `osq.toml` may name `claude`, and `[planner]` also `opencode`
- Changed: the refusals of `osq run`, `osq plan --run` and autopilot name the three harnesses
- Changed: the Set up page shows a coder osq cannot start as `idle`

## Decisions

- ADR 007: the agent gets only the variables Claude Code reads for its login and key, and git is denied in its arguments.
- ADR 017: unchanged.
- ADR 019: a tapped planner runs on the planner's harness, as its decision 5 says.
- ADR 022: Claude Code lives in the harnesses kernel behind the runners kernel's `Harness` port, and the features ask the kernel for a harness by name.
- ADR 023: arguments and stream translation are pure. Only `ClaudeHarness` starts programs.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: no stored format changes.
- ADR 026: the arguments and events follow TypeScript. Rust also gives the reason Claude Code prints, such as `Not logged in`, as the error.
- ADR 027: unchanged.
- ADR 028: no command or feature is added.
- ADR 029: `claude.bin` and `claude.sandbox` were read already.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: the program is detached, recorded and followed as pi is.
- ADR 033: autopilot plans with the same planner a person can start.
- ADR 034: unchanged; the server runs the same commands.
- ADR 035: unchanged.

## Assumptions

- A planner on opencode uses the agent `[planner]` names, `osq-planner` by default. When opencode has no such agent, the run fails and says so.
- Claude Code says with a `rejected` rate limit that the account is at its limit, as TypeScript reads it.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/rust-harnesses/spec.md`: Claude's arguments, program, events and harness, the harness by name, and the quiet stop.
- `specs/rust-config/spec.md`: which harnesses osq can start, and autopilot's reason.
- `specs/rust-run/spec.md`, `specs/rust-plan/spec.md`, `specs/rust-show/spec.md`, `specs/rust-doctor/spec.md`: they use them.
