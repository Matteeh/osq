# Tasks

## 1. The setting

- [x] 1. When `osq.toml` names a database, osq knows its id

## 2. The database

- [x] 2. When storage imports a project, its state is in a new database byte for byte
- [x] 3. When a project names a database, storage reads and writes its state there

## 3. The loop

- [x] 4. When a write reaches the database, the loop and the dashboard wake, and a missing one stops every command
