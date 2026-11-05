# Tasks

## 1. Config

- [x] 1. When osq.toml holds a watch table, the config kernel reads its poll interval, and init's template lists it

## 2. Waking

- [x] 2. When a file under openspec or a watched run folder changes, the loop kernel's wake source sends one data-free signal, and signals waiting together coalesce
- [x] 3. When the loop runs, it repeats a pass and then sleeps until a wake signal, the poll or the pass's next deadline, until its caller says stop

## 3. Gates

- [x] 4. When Rust verify runs, a linter corpus test fails unless the loop kernel is the only workspace crate that depends on notify
- [x] 5. When osq reads ADR 032, its checks name the loop kernel's wake tests and the notify corpus test
