# Tasks

## 1. Clean-up

- [x] 1. When a pass cleans up, it leaves a live run's formatter alone and never fails on a missing record

## 2. Recovery

- [x] 2. When osq stopped after a task's marker, the next run or reaction finishes the task's record

## 3. Archive

- [x] 3. When a finished task's run still holds its lock, the archive waits, and the loop finishes and archives the change after a crash
