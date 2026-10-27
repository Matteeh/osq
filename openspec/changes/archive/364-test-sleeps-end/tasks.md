# Tasks

## 1. Git ends with its hooks

- [x] 1. When a git command runs out of time, the vcs kernel kills its whole process group, so no hook git started outlives it

## 2. Land timeout tests

- [x] 2. When the land timeout tests make git slow, their hook ignores git's arguments and ends with the land that stopped on it

## 3. Bounded-children check

- [x] 3. When a test sets a git hook to a bare sleep, the bounded-children check names it

## 4. Doctor tests

- [x] 4. When a stray process runs anywhere on the machine, every doctor test except the stray tests gives the same result
