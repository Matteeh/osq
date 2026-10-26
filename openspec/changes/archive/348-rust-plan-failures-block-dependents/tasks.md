# Tasks

## 1. Storage

- [x] 1. When a caller reads a task's dead marker output, the storage kernel returns its body without frontmatter or ANSI codes

## 2. Queue across trees

- [x] 2. When vcs is enabled, queue and plan --next read the changes in every osq worktree and stacked approval, and an archived item that has not landed is archived

## 3. Failures and named items

- [x] 3. When plan --next runs with active failures or a slug, it refuses only for a red default branch or an item that needs a failing change, plans a named item, and lists the other failures in the prompt
