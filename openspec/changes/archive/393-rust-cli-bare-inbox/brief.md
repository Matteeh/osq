---
queue_item: rust-cli-bare-inbox
queue_hash: sha256:68db75a620c97d582a95a2da834e1ee448e9576bd1aff7d139faaf6e95071740
planner: null
date: 2026-11-16
---

### Goal

TypeScript's `osq` with no command shows what needs the human, which is the first thing its help tells a new user to run. `osq-rs` with no command prints the help instead, so the daily entry point differs between the two.

### Context

As of 2026-11-11:

- `src/cli/index.ts` runs the inbox for a bare `osq`, with `--json` passed through, and prints `Run osq with no command first: it shows what needs you.` at the top of its help.
- rust-cli `run_cli` gives the top-level help for no arguments. Rust `inbox` and `inbox --json` exist (270, 333).

### Requirements

- `osq-rs` with no argument, or with `--json` alone, runs the `inbox` command through `run_command` and prints what it gives.
- `--help` and `-h` still print the help, which starts with TypeScript's line about running osq with no command.
- The CLI reference JSON is unchanged.

### Non-goals

- Renaming the binary to `osq`; the switch does that.
