# Tasks

## 1. Config

- [x] 1. When osq.toml sets the watch service's keys, the config kernel reads the restart delays, the stop wait and the log cap with TypeScript's defaults, and init's template lists them

## 2. The watch feature

- [x] 2. When the watch crate is built, it writes the service's records and capped log, and gives a pass's log lines, the program's build key and the restart rule
- [x] 3. When osq watch runs, the watch feature runs the loop until its program file changes, then stops with code 75 and removes its record
- [x] 4. When osq watch runs as the supervisor, it keeps one loop running, restarts it at once on exit 75 and with a doubling wait after a crash, and ends when its record is gone
- [x] 5. When osq watch --background or --stop runs, the watch feature starts the supervisor detached, or stops the supervisor and its loop and never a task

## 3. Command line and decision

- [x] 6. When osq-rs lists its features, watch is registered after init with its two options
- [x] 7. When osq reads ADR 032, its checks name the watch feature's loop, supervisor and service tests, and the watch service leaves its open list
