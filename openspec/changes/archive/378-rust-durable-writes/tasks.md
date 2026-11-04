# Tasks

## 1. The appender

- [x] 1. When Rust osq appends a line, the storage kernel writes it whole in one write and syncs it, and storage's own done markers are written durably

## 2. Move every writer, one crate at a time

- [x] 2. When Rust osq run appends an event or writes a dead, regressed or pause marker, it uses the storage appender and the durable write
- [x] 3. When Rust osq approve or reject appends an event or writes an approval, stack, stop or rejection marker, it uses the storage appender and the durable write
- [x] 4. When Rust osq retry appends its retry event, it uses the storage appender
- [x] 5. When Rust osq archive regresses a change or records its specs, it uses the storage appender and the durable write
- [x] 6. When the Rust sync kernel appends an event or writes a stop marker, it uses the storage appender and the durable write
- [x] 7. When the Rust vcs kernel appends a tree record, it uses the storage appender
- [x] 8. When the Rust loop records a conflict or a failed lane, it uses the storage appender

## 3. The gate

- [x] 9. When Rust verify runs, a linter gate fails on any append to a file outside the storage kernel
