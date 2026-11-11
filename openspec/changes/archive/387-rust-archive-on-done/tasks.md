# Tasks

## 1. Delivery

- [x] 1. When a reaction moves its change folder away, delivery ends for that change, writes no cursor and never makes the folder again

## 2. Archive reaction

- [x] 2. When a done, done_manual or retry event is delivered and every task is done, the archive feature archives the change, and reports a failed archive once per event
- [x] 3. When osq reads ADR 031, its checks name the archive feature's reaction and delivery tests, and archive is no longer listed as an open reaction
