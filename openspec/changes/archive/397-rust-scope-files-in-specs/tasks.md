# Tasks

## 1. scope_files in the specs kernel

- [x] 1. When the specs kernel resolves a task's scope entries, scope_files gives the files the loop kernel gave, and the loop kernel calls it there

## 2. Features off the loop kernel

- [x] 2. When lint, show, run and archive resolve scope entries, they call the specs kernel's scope_files and do not build against the loop kernel

## 3. Loop export removed

- [x] 3. When the workspace builds, the loop kernel no longer exports scope_files
