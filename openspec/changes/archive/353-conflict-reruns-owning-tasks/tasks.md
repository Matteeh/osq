# Tasks

## 1. Sync takes the default branch's version

- [x] 1. When a sync is told to take the default branch's version of conflicted paths, it resolves them and stops only on the rest, naming them

## 2. Merge conflicts reopen owning tasks

- [x] 2. When the approval merge conflicts, approve reopens the tasks from the first owner on and keeps the rest, or stops when no task owns a file

## 3. No restart

- [x] 3. When a change has a conflict trigger, approve merges and reopens instead of restarting, and the change runs, archives and lands

## 4. Lookup during the archive's verify

- [x] 4. When the living spec already holds a change's delta, as during the archive's verify, scenario lookup reads it without a merge refusal
