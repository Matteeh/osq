# Spec Delta: rust-linter

## MODIFIED Requirements

### Requirement: State stays behind storage
No crate of this repository SHALL name osq's state in more files than the
linter kernel's `ACCEPTED_STATE_NAMES` lists for it, so new code reaches osq's
state only through the storage kernel (ADR 034 section 4). That list is the
only place the accepted numbers are kept. A change SHALL only ever lower a
number or remove a crate from it. Only the crates whose
texts tell an agent where its result file goes are listed, and the linter
kernel, which looks for the names.

#### Scenario: Workspace state names never grow
- **WHEN** the corpus test runs `state_name_growth` on this repository's `workspace_state_names` with `ACCEPTED_STATE_NAMES`
- **THEN** it gives nothing, and a failure lists each finding's display on its own line
