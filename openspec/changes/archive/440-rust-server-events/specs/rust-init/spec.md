## MODIFIED Requirements

### Requirement: Init server settings
The `osq.toml` that `init` writes SHALL end with the server's settings, in
the form "Init config file" gives every table: a note, then rust-config
"Serve settings" keys commented out with their defaults.

#### Scenario: Config template lists the server
- **WHEN** a test reads the lines of `crates/features/init/src/osq.toml` from `# [serve]` up to the next empty line or the end of the file
- **THEN** they are `# [serve]`, `# port = 4173`, `# allowedHosts = []`, `# maxCalls = 8` and `# eventDebounceMs = 100`, in that order, they come after the line `# [retry]`, and the line just before them is `## [serve] is the server osq serve starts: its loopback port, the host names it answers to besides loopback, such as "box.example.ts.net", how many calls run at once, and how many milliseconds of file changes make one event for the browser.`
