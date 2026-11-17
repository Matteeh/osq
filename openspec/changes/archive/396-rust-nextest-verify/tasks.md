# Tasks

## 1. Scratch folders

- [x] 1. When two Rust tests run at the same time in separate processes, no two of them use the same scratch folder

## 2. Verify script

- [x] 2. When the Rust verify script runs, it checks cargo-nextest is installed, runs the workspace tests with it and the doctests with cargo test

## 3. cargo-mutants and CI

- [x] 3. When cargo-mutants or Rust CI runs the Rust tests, cargo-mutants uses cargo-nextest and CI installs it first
