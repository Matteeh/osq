# Tasks

## 1. Languages and config

- [x] 1. When code asks a path's language, rust-core gives it from the nearest manifest
- [x] 2. When osq.toml holds a format table, the config reads each language's format command
- [x] 3. When osq's own osq.toml is built from osq.config.ts, it holds the format commands

## 2. Format step

- [x] 4. When a task changed scoped files, Rust run formats each language's files with its own command before verify
