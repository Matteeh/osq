# Tasks

## 1. Kernels

- [x] 1. When core decides a stacked approval, it reads its stacked-on lines and waits, halts or cuts as TypeScript's decideStackCut does
- [x] 2. When osq reads a dependency's state or a stacked approval's next step, the vcs kernel reads it for approve and the loop alike

## 2. Cut

- [x] 3. When approve runs with --cut, it cuts a stacked approval into its branch and worktree, waits, or halts it as TypeScript's watcher does
- [x] 4. When a loop pass finds a stacked approval it may cut or must halt, it starts one cut lane for it that runs approve --cut

## 3. Decision

- [x] 5. When osq reads ADR 031, it says a stacked approval is cut as a scheduled start that runs approve --cut
