---
title: osq serve opens the dashboard
depends_on: ["448"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

One installed program gives the whole product. `osq serve` prints an address,
and that address opens the dashboard, with nothing else to build, install or
start.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on 2026-12-30 on a copy of this repository, on top of the
code of 448. Every test of the server passed, and none of the 30 mutants was
missed. A release build without `ui/dist` failed. One with it, moved away from
the repository's files, opened Home, Changes, Graph, Report and Docs in a
browser, 1280 and 390 pixels wide, with no error in the console and nothing
wider than the window.

## Non-goals

- New screens or changes to `packages/ui`.
- `osq server start` and `stop`, and `/api/server`, which are `rust-server-start`.
- Faster documents. The graph and the report read the whole archive on each request, which is an item of its own.
- `osq serve --open`.

## Surface

- Changed: the address of `osq serve` opens the dashboard, where it was 404.
- Changed: `scripts/install-osq.sh` refuses when the dashboard is not built.
- Added: the crate `rust-embed`, which ADR 034 names. The program grows by about 0.8 MB.

## Decisions

- ADR 022: the files belong to the server crate, which no feature sees.
- ADR 023: unchanged.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: nothing is written to disk.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: no new key.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: section 10 as written. Its last rule about the dashboard gets its tests.
- ADR 035: unchanged.

## Assumptions

- The page is the same whoever asks. What it may do is decided by the paths below `/api/`.
- A build that is not a release reads the dashboard once, when the server starts. Work on the dashboard itself uses `vite dev`.
- No test builds a release, because it takes minutes. That one without the dashboard fails, and one with it shows every screen, was checked by hand.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-server/spec.md`: adds "Dashboard files" and "Dashboard pages"; "HTTP server", "Operation routes", "JSON answers" and "Serve command" name them.
- `specs/rust-cli/spec.md`: "Install script" checks for the dashboard first.
- `specs/rust-core/spec.md`: "Rust rebuild decisions" lists ADR 034's two new checks.
