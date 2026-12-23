---
queue_item: rust-server-adr
queue_hash: sha256:c93c6fcfb1cd454a92bfa805658995affa80d093f979ca3524dd2c3ba73e04fd
planner: null
date: 2026-12-23
---

### Goal

The server is built in Rust, right after the switch. The choices every later server change rests on need a decision first, and this change writes only that decision.

### Context

- ADR 022 places the server in `crates/apps/server` and says a feature crate holds its logic, its subcommand and its server routes. ADR 028 leaves routes out of the `Feature` trait until the server is built. ADR 030 says the server delivers events the same way the CLI and the loop do.
- ADR 014 says what server mode is: an addition, on its own clone, running the same command functions. ADR 013 covers allowed hosts. Both were written for TypeScript.
- ADR 032 covers the Rust loop's runtime.
- The TypeScript server in `src/core/web/` serves the dashboard's JSON under `/api`, server-sent events at `/api/events`, and the write actions. The dashboard in `packages/ui` reads only those.

### Requirements

- The ADR decides, each with the options turned down and why:
  - the HTTP library, and whether the server needs an async runtime;
  - how a feature crate gives the server its routes;
  - live updates: how a browser learns that something changed;
  - write actions: how a tap runs the same command function as the CLI, and what protects it from other sites;
  - whether the first version serves today's `/api` JSON unchanged, so the existing dashboard works on it, which is the human's preference;
  - how the built UI gets into the Rust binary;
  - which decisions of ADR 013 and ADR 014 carry over, and which it replaces for the group `rust`.
- It names the checks that will enforce it, as ADR 024 asks.
- It says how one server could later serve several projects without changing its paths. It does not build that.

### Non-goals

- Any server code.
- Sign-in, push notifications and a phone app.
