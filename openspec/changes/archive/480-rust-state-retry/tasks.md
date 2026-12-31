# Tasks

## 1. Name what a retry copies

- [x] 1. When a command may have to undo its records, storage copies them and puts them back

## 2. Ask storage

- [x] 2. When someone retries a task, the retry reads and keeps its records through storage
- [x] 3. When a conflict or a refused commit ends a retry, storage holds its records, and the gate holds the feature to it
