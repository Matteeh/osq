---
title: osq init leaves a project that is ready to use
verify: sh scripts/verify-rust.sh
depends_on: [497]
features:
  reads: [rust-config, rust-core]
---
## Goal

On 2027-01-02 an empty project was set up with the Rust osq from nothing to a
landed change. Five things in the setup were in the way:

- Git is off in the new `osq.toml`, so nothing lands and no planner starts from
  the dashboard, and nothing says so.
- A project on opencode needs two agent files. `osq doctor` said to run
  `osq setup`, a command the Rust osq does not have.
- `.env.example` explains settings of the TypeScript osq. No Rust command reads
  a `.env` file.
- `osq init` ended with `initialized successfully` and no word on what to do next.
- A second project's `osq server start` failed with `Address already in use` and
  no way out.

This change fixes all five.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines.

## Non-goals

- Asking questions during `osq init`, or finding installed agents.
- Picking a free port by itself.
- A new project on the database. ADR 035 makes that a choice of its own.
- Changing a project that has an `osq.toml`.

## Surface

- Changed: `osq init` turns git on in a git repository, writes opencode's agents when the config names opencode, writes no `.env.example`, and says what to do next
- Changed: `osq doctor` says `run osq init` for opencode's files and also misses the agent for plans
- Changed: `osq server start` says which setting to change when the port is taken

## Decisions

- ADR 003: git on means osq commits on its own branches, as before. A person still approves, and every setting stays in `osq.toml`.
- ADR 007: opencode's agents keep TypeScript's denials.
- ADR 017: unchanged.
- ADR 022: the opencode files are written by the init feature, the only one that scaffolds.
- ADR 023: unchanged.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: no stored format changes.
- ADR 026: `init` differs from TypeScript in the ways the requirement lists.
- ADR 027: unchanged.
- ADR 028: no command is added.
- ADR 029: every setting stays readable in `osq.toml`; the defaults do not change.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: unchanged.
- ADR 035: unchanged.

## Assumptions

- A person who starts a new project in a git repository wants osq to land into it. Git stays off without one.
- `osq <osq@noreply.invalid>` is a good first author for osq's commits, because it can never be a real person's address.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

The deltas are in `specs/`.
