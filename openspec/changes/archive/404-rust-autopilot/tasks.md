# Tasks

## 1. Kernels

- [x] 1. When osq.toml holds an autopilot table, the config reads it and says what blocks autopilot
- [x] 2. When osq reads or writes an autopilot marker or writes an autopilot stop, storage keeps TypeScript's bytes

## 2. Autopilot

- [x] 3. When the loop runs queue --autopilot, the plan feature makes and starts a planner for each eligible queue item, up to maxPlanners
- [x] 4. When autopilot may plan, each loop pass runs the autopilot step on its own lane and logs it only when it fails
- [x] 5. When plan_linted reports a ready plan for an autopilot change under an approved queue item, the approve feature approves it as osq approve does

## 3. Showing it

- [x] 6. When autopilot is on, osq doctor prints an autopilot line and fails while autopilot cannot plan
- [x] 7. When autopilot's planner left a change not ready, the inbox shows the planner's outcome with osq plan

## 4. Decision

- [x] 8. When osq reads ADR 033, its checks name the headless planner's tests and every autopilot test
