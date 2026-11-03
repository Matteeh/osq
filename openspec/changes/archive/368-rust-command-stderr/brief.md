---
queue_item: rust-command-stderr
queue_hash: sha256:b9d348bb15ad420ebd6b8f09e7b344058f9fb6ebda2ba86bd5ab2a0d0dda6b3c
planner: null
date: 2026-11-03
---

### Goal

A Rust feature returns one text for stdout, so lines TypeScript prints on stderr were dropped: the sync's progress lines and `osq message`'s `Branch: osq/<folder>`. A feature can return stderr lines too, so scripts reading stdout keep working and humans see progress.

### Context

As of 2026-10-26:

- `osq_core::Output` holds `text` and `code` (`crates/core/src/feature.rs`); the CLI prints `text` to stdout.
- TypeScript `src/cli/sync.ts` passes a progress callback writing each line to stderr; `src/cli/message.ts` writes `Branch: <branch>` to stderr. 304 dropped both in Rust.

### Requirements

- `Output` carries stderr lines, built through its constructors so features that set none still build (ADR 028), and the CLI prints them to stderr.
- `osq sync` prints the sync kernel's progress lines on stderr, and `osq message` prints `Branch: osq/<folder>`, with TypeScript's texts.
- Stdout of every command is unchanged byte for byte; existing goldens pass.

### Non-goals

- Streaming lines while a long command runs; lines print when the command returns.
- Logging levels.
