## MODIFIED Requirements

### Requirement: Background start
In the start mode `WatchFeature` SHALL start the supervisor detached from
the terminal, as ADR 012 section 1 says:

1. It refuses a live record as "Watch command" says.
2. It creates the watch state folder and opens the log for appending.
3. It starts the program with the arguments `watch` and `--supervisor`,
   in the root, with no stdin, with stdout and stderr appended to the
   log, and as the leader of a new process group, so the terminal's
   signals do not reach it, and does not wait for it. A program that
   cannot be started fails with `FeatureError::failed("watch", "cannot
   start the watch service: <error>")`.
4. It gives `Output::text("osq watch is running in the background (pid
   <pid>). Log: <log>\n")`, TypeScript's line, with the supervisor's pid.

It writes no record: the supervisor writes its own when it starts.

#### Scenario: Service start
- **WHEN** a test runs `watch` with `--background`, with a scratch home, the crate's fake supervisor as the program and a scratch project
- **THEN** it gives `osq watch is running in the background (pid <pid>). Log: <state>/watch.log\n`, and within 3 seconds the fake supervisor has recorded, in one complete line, that pid, the arguments `watch --supervisor` and the project root as its folder, `watch.log` holds its line `supervisor says hello`, and field 5 of `/proc/<pid>/stat`, its process group, is that pid

#### Scenario: Service start refused
- **WHEN** a test runs `watch` with `--background` on a scratch project whose watch state folder holds the row's record naming the test process's own pid, or with a program path that does not exist
- **THEN** it fails with a `Failed` error with the row's message, and the fake supervisor never starts:

| Case | Message |
|---|---|
| `service.json` with the log `/l/watch.log` | `osq watch is already running in the background (pid <pid>). Log: /l/watch.log. Stop it with osq watch --stop` |
| `watcher.json` | `osq watch is already running in a terminal (pid <pid>)` |
| a missing program, no record | starts with `cannot start the watch service: ` |
