# Tasks

## 1. Config

- [x] 1. When osq.toml sets taskStallSeconds, the config kernel reads it into the timeouts, 900 seconds by default, and init's template lists it

## 2. Process supervision

- [x] 2. When the harness runner starts a program, it runs it in its own process group, stops the group on a stall, and records the process while it runs
- [x] 3. When the run feature starts a task, the runner settings carry the stall and the task request carries the process record path to every start
- [x] 4. When pi writes no output for the stall time, the pi harness stops its process group and gives a stalled, timed-out exit naming the stall
- [x] 5. When a task's pi stalls, osq run kills the task as timeout with a dead marker naming the stall and leaves no process record behind

## 3. ADR checks

- [x] 6. When osq reads ADR 032, its checks name the process group, stall and record tests, and its open list names rust-task-adoption
