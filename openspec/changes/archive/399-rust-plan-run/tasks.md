# Tasks

## 1. Kernels

- [x] 1. When an event line has the type plan_ran or plan_linted, core reads it into its Event variant and writes it back unchanged
- [x] 2. When osq reads or writes a change's plan-run record, storage keeps TypeScript's bytes and gives the planner run that counts
- [x] 3. When osq.toml holds a planner table, the config says the planner is named

## 2. Plan

- [x] 4. When osq plan <id> --run --worker runs, the plan feature plans the change in a scratch worktree, copies back the plan files and records plan_ran
- [x] 5. When osq plan <id> --run starts a planner, it starts the worker detached, records it running, and refuses while one runs

## 3. Lint and approve

- [x] 6. When a plan_ran event with outcome planned is delivered, the lint feature lints the change, finishes its plan-run record and records plan_linted
- [x] 7. When a planner is running for a change, osq approve refuses it until the planner finishes
