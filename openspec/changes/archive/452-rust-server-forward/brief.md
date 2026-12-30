---
queue_item: rust-server-forward
queue_hash: sha256:0d67a87b62ee505c6ba0063dd22a28c216b08685a80e4f835c41fe1f4c2a4d6a
planner: null
date: 2026-12-30
---

### Goal

With a server configured, Rust `osq` runs its commands there and prints what they print, so a person or an agent on another machine works on the server's project.

### Context

ADR 034 section 9 and ADR 014. The human decided on 2026-12-30 that only Rust `osq` talks to the Rust server, with plain command-line arguments; the TypeScript client and its parsed options are not supported. The TypeScript code to learn from is `web-remote.ts` and `web-remote-files.ts` in `src/core/web/`, and `remote-client.ts`, `remote-commands.ts`, `remote-plan.ts` and `remote-transport.ts` in `src/cli/`. Rust osq reads `OSQ_SERVER` today only to refuse: `osq mcp` does not start when it is set.

### Requirements

- A forwarded command is its name and its arguments as typed, and runs through `run_command`. Its access decides whether a server may run it, and `Local` never runs.
- The paths exist only when the server runs as an osq server, never for `osq serve`. They have a token of their own and the proof a tap needs.
- A long command keeps its connection open until it ends.
- The plan folder of an unapproved change can be fetched and sent back, so a planner on another machine works on local files, and nothing else on the server can be written that way.
- Without a server configured, every command works exactly as today.

### Non-goals

- The TypeScript client.
- Sign-in, or listening on any address other than loopback.
- Showing a command's output line by line while it runs.
