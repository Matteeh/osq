# Tasks

## 1. Conflict reaction

- [x] 1. When a conflict_found event is delivered, the retry feature passes over a conflict that waits or is gone, and stops the change for planning when no task owns a conflicted file
- [x] 2. When every conflicted file is owned by a task, the retry feature syncs the change taking the default branch's version and reopens the owning task and every done task after it

## 2. Decision record

- [x] 3. When osq reads ADR 031, its checks name the retry feature's two conflict tests, and the conflict reaction is no longer listed as open
