# rust-init

## MODIFIED Requirements

### Requirement: Init notice settings
The `osq.toml` that `init` writes SHALL end with the notice settings, in the
form "Init config file" gives every table: a note, then rust-config "Notice
settings" keys commented out with their defaults.

#### Scenario: Config template lists the notices
- **WHEN** a test reads the lines of `crates/features/init/src/osq.toml` from `# [notices]` up to the next empty line or the end of the file
- **THEN** they are `# [notices]`, `# maxShown = 5`, `# maxTasks = 6`, `# maxResolvedFiles = 15`, `# quickTasks = 2`, `# quickRequirements = 3`, `# wideUses = 10` and `# rulePaths = []`, in that order, they come after the line `# [serve]`, and the line just before them is `## [notices] says when osq approve and the change page point at a plan before you approve it: how many notices lead, how many tasks or files are many, what a plan that needs only a quick look may hold, how many parts make a part widely used, and which paths besides osq's own rule files hold rules.`
