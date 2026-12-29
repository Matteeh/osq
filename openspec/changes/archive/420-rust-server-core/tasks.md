# Tasks

## 1. The server

- [x] 1. When osq.toml holds a [serve] table, osq reads the port, the allowed hosts and the number of calls at once
- [x] 2. When a caller asks for an operation, dispatch finds the project, checks the access and runs it through the loop
- [x] 3. When osq serves a project, HTTP answers each operation's path as JSON and refuses foreign hosts and other methods

## 2. The gates and the command

- [x] 4. When the server reaches around its layers, the linter names the crate or the line
- [x] 5. When a person runs osq-rs serve, it answers with the operations of the registered features
- [x] 6. When osq reads ADR 034, its checks name the server's tests and its table lists only what is still missing
