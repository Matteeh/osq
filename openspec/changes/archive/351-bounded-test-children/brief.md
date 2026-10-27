---
queue_item: bounded-test-children
queue_hash: sha256:0044722bcca92df2cb33d4c2966eb39c2cce9f1e985e2c2aae32ebda8d5b6cf2
planner: null
date: 2026-10-26
---

### Goal

A child process that a test starts on purpose to resist stopping cannot outlive the test by more than a few seconds, even when the test is killed or a mutant breaks the code that should stop it.

### Context

- On 2026-10-24 a `/bin/sh -c trap '' TERM; echo started; while :; do :; done` process had run for 2 days 18 hours at about 95% CPU, orphaned under init. It began on 2026-10-22 at about 00:01, while change 268 (Rust verify command) was being built. An early `crates/kernel/harnesses/tests/verify_command.rs` used `while :; do :; done` children, and the archived version still has one in the trap test.
- `run_verify` starts its command in its own process group, so killing the test process (as cargo-mutants does on a timeout, or when a mutant breaks the kill) never reaches the child.
- Today's signal tests bound their children (`sleep 2`, or a loop of 100 × `sleep 0.1`), but nothing stops a new test from looping forever again.

### Requirements

- A check run by `sh scripts/verify-rust.sh` fails when a file under `crates/*/tests/` or `crates/**/tests/` holds a shell command with an unbounded loop or sleep (`while :`, `while true`, `sleep infinity`, `tail -f`, `yes`), naming each file and line.
- The same check runs in the TypeScript verify over `tests/`.
- Every existing test that trips the check is rewritten with a bounded child that still proves the same behaviour.
- The check has tests for a bounded child, each unbounded form, and a file without children.
- The executor instructions (the Rust and TypeScript test rules in `AGENTS.md` and `CLAUDE.md`) say that a test's child processes must end on their own within seconds.

### Non-goals

- Killing leaked processes; `stray-process-report` reports them, and the Rust watcher will reap them.
- Changing how `run_verify` or the TypeScript runner kill process groups.
