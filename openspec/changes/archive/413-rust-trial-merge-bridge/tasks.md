# Tasks

## 1. The trial merge

- [x] 1. When two branches share more than one base, the older trial merge counts only the paths that conflict for every base
- [x] 2. When a landed change is under one side, the sync kernel's trial merge joins it to its landed tip before looking for conflicts

## 2. Its callers

- [x] 3. When the change under a running change lands, the loop pass finds no false conflict
- [x] 4. When a delivered conflict is only a landed change's own lines, retry reopens nothing and stops nothing
