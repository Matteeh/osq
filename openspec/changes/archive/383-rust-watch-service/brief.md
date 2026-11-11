---
queue_item: rust-watch-service
queue_hash: sha256:60b3d26d5c97914a2481240e5984a0971466a0ad9f3270adb7a1c08efaaed7a3
planner: null
date: 2026-11-10
---

### Goal

ADR 032 section 6 carries ADR 012's watch service over to Rust: one supervisor and one loop per project, `osq watch --background` and `osq watch --stop`, records under `~/.osq/watch/<hash>/`, a size-capped log, restart backoff, and an immediate restart on exit 75 for a new build. The Node worker becomes the Rust loop process, and the new-build check reads the installed `osq` binary. Stopping the loop never stops a task; the next loop adopts it.

### Context

As of 2026-11-02:

- The TypeScript service is described by ADR 012 and the watch requirements in the living specs; its config keys keep their names where the meaning is the same.
- No Rust `watch` command or feature crate exists yet; this item creates the feature crate and registers it in the CLI.
- After rust-loop-wake and rust-loop-reap, the loop kernel can run passes forever and adopt and reap by records.

### Requirements

- `osq watch` runs the loop in the foreground; `--background` starts the supervisor, which starts and restarts the loop; `--stop` stops the supervisor and the loop, never a task.
- Records, log cap, backoff and exit 75 behave as ADR 012 says, with config keys named as there.
- The loop exits 75 between passes when the installed `osq` binary changed since it started.
- The service never builds osq and never runs git.
- Tests run the supervisor with a fake loop program that exits on its own, covering a start, a stop with a recorded task still alive, a crash with backoff and an exit 75.

### Non-goals

- Retiring the TypeScript watcher; the switch is its own item.
- The server.
