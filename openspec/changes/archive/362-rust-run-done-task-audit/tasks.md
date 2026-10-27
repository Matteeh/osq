# Tasks

## 1. Done marker scope

- [x] 1. When a Rust task is done, its done marker records the task's scope hash and files as TypeScript's does

## 2. Done task audit

- [x] 2. When Rust osq run starts an attempt, it labels each changed file of each done task with its writer, recertifies on known writers and a green verify, and regresses the task otherwise
