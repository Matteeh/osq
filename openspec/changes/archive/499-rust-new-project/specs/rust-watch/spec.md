# rust-watch

## MODIFIED Requirements

### Requirement: Server start
`server start` SHALL refuse a live server, read with rust-storage "Server
record", with `osq server is already running (pid <pid>). Log: <log>. Stop it
with osq server stop`, and a port it cannot listen on with `cannot listen on
127.0.0.1:<port>: <error>; the server of another project may use it, so set another port under [serve.server] in osq.toml`, so that a start never says it runs when another
program has the port. Then, only when the project has neither a live service nor
a live watcher, it SHALL do what `watch --background` does.

Then it SHALL start the program with `server --supervisor`, as "Background
start" starts the watch service's, with `server.log` in the watch state folder
as its log, or fail with `cannot start the server: <error>`. The output SHALL be
the watch service's line, when it was started, and `osq server is running in the
background (pid <pid>) at http://127.0.0.1:<port>/p/<project>/. Log: <log>`. It
writes no record.

#### Scenario: Server starts
- **WHEN** `server start` runs with a fake program in a project with no record, with a live watcher and with a live service
- **THEN** the first starts `watch --supervisor` and `server --supervisor` and prints both lines, with the project's address, and the server's output goes to `server.log`; the others start only `server --supervisor` and print only its line

#### Scenario: Server start refused
- **WHEN** `server start` runs with a live server, with another program on the port, and with a program that does not exist
- **THEN** each fails with its text, and nothing started
