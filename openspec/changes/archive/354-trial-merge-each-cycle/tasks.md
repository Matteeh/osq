# Tasks

## 1. Vcs port

- [x] 1. When git can trial-merge two branches, the Vcs port reports the conflicted paths in either merge-tree form without writing, and doctor names the form

## 2. Trial conflict

- [x] 2. When a running change's branch would conflict with the default branch or an earlier unlanded change, osq finds the first side and its files without writing, and merges each pair of tips once

## 3. Watcher

- [x] 3. When a running change's next task is about to spawn and a trial merge finds a counted conflict, the watcher records it and halts the change as a sync conflict instead of spawning

## 4. Show

- [x] 4. When an active change has a change-level halt marker, osq show prints its reason and first line after Next and carries it as halt in JSON
