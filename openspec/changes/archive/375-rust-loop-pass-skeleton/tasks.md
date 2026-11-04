# Tasks

## 1. Core events

- [x] 1. When an event line has the type conflict_found or lane_failed, core reads it into its Event variant and writes it back unchanged

## 2. The pass

- [x] 2. When a pass reads its inputs, the loop kernel lists changes across trees with each next task, reads the holds, and records trial-merge conflicts once
- [x] 3. When the loop runs a pass, it runs housekeeping, holds, schedule and delivery in order and starts one lane thread per change that reports finished or failed

## 3. ADR checks

- [x] 4. When osq reads ADR 031 and ADR 032, their checks name the loop kernel's pass, conflict, dependency and lane tests
