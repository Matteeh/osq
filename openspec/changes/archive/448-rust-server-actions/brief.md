---
queue_item: rust-server-actions
queue_hash: sha256:99e1e49c3d88a1a96ed7c729caa6b5fe750b439c3520f6b97d80d9d90e71ee77
planner: null
date: 2026-12-30
---

### Goal

The human decides from a phone or a browser: a tap on a change's page runs the same command as the command line.

### Context

ADR 034 section 9, with the protection of ADR 013. The TypeScript code is `web-actions.ts` and `web-write.ts` in `src/core/web/`. The contract is web-inspection "Loopback write actions" and "Change actions". Forwarded commands are in `rust-server-forward`: TypeScript serves them only on an osq server, never from `osq serve`.

### Requirements

- A tap names one of the actions the change offers, and dispatch runs that command through `run_command`. The browser never sends a command line.
- A write needs an allowed host, an allowed origin, a JSON body and the token of this server start.
- One tap runs at a time per project, and a second one gets 409.
- A long command keeps its connection open until it ends.

### Non-goals

- Sign-in, or listening on any address other than loopback.
- Showing a command's output line by line while it runs.
