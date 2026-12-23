# Tasks

## 1. Pieces

- [x] 1. When osq applies a saved patch, git writes its changes to the tree except the excluded paths
- [x] 2. When osq.toml holds a retry table, the config reads whether retries restore the dead patch
- [x] 3. When a retry restored a dead patch, the executor prompt says what it restored and left out

## 2. Restore

- [x] 4. When a task died only on its scope or test gate and retries restore, the retry starts from its dead patch
