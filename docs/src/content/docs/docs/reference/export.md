---
title: Exported files
description: What osq export writes into a folder, so you can open it without osq.
---

`osq export <folder>` writes everything osq knows about the project as plain files in a new or empty folder. A relative folder starts at the project's root, and the command creates it when it is missing. It changes nothing in the project.

```sh
osq export out/copy
```

The folder holds the queue, the project's records and every change osq knows about. Specs, decisions and code are not exported, because git has them.

| Path | What it is |
|---|---|
| `openspec/queue.md` | the planned work that has not started |
| `openspec/.run/` | what osq recorded about the queue |
| `openspec/changes/<name>/` | a change that is not finished. `archive/` holds finished ones and `rejected/` rejected ones |
| `proposal.md`, `specs/`, `tasks.md`, `tasks/<n>.md` | the plan |
| `.run/approved` | the hash of the plan that a person approved |
| `.run/events/<n>.jsonl`, `.run/events/change.jsonl` | what happened, one JSON object a line with `type`, `timestamp` and `data` |
| `.run/done/<n>`, `.run/dead/<n>.md`, `.run/regressed/<n>.md` | how a task or the change ended. `.1`, `.2` and so on before the ending are earlier attempts |
| `.run/results/<n>.md` | what the agent wrote about its work |
| `.run/plan.jsonl` | the planning sessions |

Logs and the raw output of agents are not exported.
