# Tasks

## 1. Config

- [x] 1. When osq.toml sets the change lock wait or retry, the config kernel reads them into Timeouts with their defaults and errors

## 2. Change lock

- [x] 2. When a writer takes a change's lock, the loop kernel records its holder, and a busy lock skips, waits or refuses by who holds it
