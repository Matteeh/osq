# Tasks

## 1. The rule

- [x] 1. When stacked approvals wait for each other, core finds the circle and its way out, and storage reads it from disk

## 2. Approve and reject

- [x] 2. When approve works out what a change waits for, it leaves out overlaps that already wait for it, and the cut leaves dropped overlaps out of the worktree
- [x] 3. When a stacked approval waits in a circle, osq reject withdraws it although it is healthy

## 3. Show and inbox

- [x] 4. When a change waits in a circle, osq show and osq status name the circle and the command that breaks it
- [x] 5. When approved changes wait for each other in a circle, the inbox lists the circle and the command that breaks it
