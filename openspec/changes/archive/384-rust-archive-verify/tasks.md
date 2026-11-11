# Tasks

## 1. Verify before archive

- [x] 1. When Rust osq archive archives a change, it first runs each task's verify, the proposal's verify and its check, records each run, and stops on a red one
- [x] 2. When a verify or check names a path the tree does not hold, Rust osq archive does not run it and stops with verify_path_missing
