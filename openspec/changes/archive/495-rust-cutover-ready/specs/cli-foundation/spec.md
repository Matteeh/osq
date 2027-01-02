# Spec Delta: cli-foundation

## ADDED Requirements

### Requirement: Projects on a database
The TypeScript osq reads and writes only files. In a project whose `osq.toml` has
a `[state]` table with `database`, every command that runs there SHALL fail before
it does anything, with `this project's state is in a database, which the TypeScript osq
cannot read; use the Rust osq`. A command that `OSQ_SERVER` sends to a server goes
on as before.

#### Scenario: A project on a database
- **WHEN** a test runs `osq`, `osq status` and `osq new a-change` in a project with a database, and checks projects with no `osq.toml`, no `[state]` table, one without `database`, and one where that line is a comment
- **THEN** the commands fail with the text above and write no file, and the other projects pass the check
