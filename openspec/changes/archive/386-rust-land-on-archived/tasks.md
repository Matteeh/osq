# Tasks

## 1. Land rule and candidates

- [x] 1. When core is asked which archived change lands next, it gives the first auto one that is not stopped, waiting or already tried, and none while one is landing
- [x] 2. When the loop kernel lists land candidates, it gives each archived change in an osq worktree that has not landed, with its mode, stop, waits and commits

## 2. Land in the pass

- [x] 3. When a pass schedules, the loop starts one land lane for the next auto candidate and tries a change again only after its commits moved
- [x] 4. When osq reads ADR 031, an auto change lands as a scheduled start, and its checks name the land schedule, land candidate and pass land tests
