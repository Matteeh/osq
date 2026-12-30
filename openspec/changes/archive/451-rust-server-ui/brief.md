---
queue_item: rust-server-ui
queue_hash: sha256:ef884d9801ce00a3f38e5b92fa2bca416fc37d167aff719ff4d6b01037e2f938
planner: null
date: 2026-12-30
---

### Goal

Installing `osq` gives the whole product: `osq serve` opens the dashboard with nothing else to build or install.

### Context

ADR 034 section 10. The dashboard is `packages/ui`, built to `ui/dist`, about 620 kB. The TypeScript code is `web-static.ts` in `src/core/web/`: content types, caching and the content security policy. `scripts/install-osq.sh` makes the release build, and `pnpm build` makes the dashboard.

### Requirements

- A release build embeds the built dashboard with `rust-embed`, and fails when the dashboard was not built. Cargo never runs Node.
- Any other build compiles without the dashboard, reads the folder from disk when it exists, and otherwise serves a page that says how to build it.
- The dashboard runs unchanged on the Rust server, and the plan lists the screens checked in a browser, on a phone-sized window too.

### Non-goals

- New screens or changes to `packages/ui`.
- `osq server start` and `stop`, which are `rust-server-start`.
