# Spec Delta: rust-watch

## MODIFIED Requirements

### Requirement: Server stop
`server stop` SHALL remove the live server's record, and wait up to
`watch.stopWaitSeconds` for its supervisor to end. It prints `osq server stopped
(pid <pid>)`, or `osq server is stopping after its running action (pid <pid>)`
when it has not ended by then, and never sends it a signal, so no command is cut
off. With no live server it prints `osq server is not running`. Then it SHALL do
what `watch --stop` does and print that line.

#### Scenario: Server stops
- **WHEN** `server stop` runs with no server, with a stand-in that ends when the record is gone, and with one that works at least three seconds longer than the wait
- **THEN** each prints its line and then that osq watch is not running in the background, the record is gone, and both stand-ins end by themselves
