# Tasks

## 1. Rust version

- [x] 1. When the workspace is read, its rust-version equals the pinned toolchain, and clippy passes under it with each flagged Duration written in minutes

## 2. Profile and unused settings

- [x] 2. When the workspace builds for dev or tests, it keeps line tables only, backtraces still name file and line, and no unused dependency or empty table remains

## 3. Locked builds

- [x] 3. When verify or Rust CI builds or tests the workspace, each cargo call passes --locked, and verify fails on a lock file that does not match the manifests
