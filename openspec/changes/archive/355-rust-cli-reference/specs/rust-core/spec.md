## ADDED Requirements

### Requirement: Command reference data
A `Command` SHALL also hold its `group: CommandGroup`, its `arguments:
Vec<CommandArgument>` and its `options: Vec<CommandOption>`, which the CLI
reference prints. `Command::new` gives `CommandGroup::Other` and no
arguments or options, so a feature that sets none still builds. Three
builders take the command and return it changed: `in_group(group)` sets the
group, `with_argument(name, description)` appends a `CommandArgument { name,
description }`, and `with_option(term, description)` appends a
`CommandOption { term, description }`, each in call order. A `name` is the
argument as the usage writes it, such as `<id>` or `[paths...]`, and a
`term` the option with its short form and value, such as `-p, --print` or
`--brief <file>`.

`CommandGroup` is `Everyday`, `SetupAndRunning`, `Inspection`, `Plumbing`
or `Other`, in that order, and `title()` gives `Everyday`, `Setup and
running`, `Inspection`, `Plumbing` and `Other`, the titles of TypeScript's
`COMMAND_GROUPS` and the docs page's last section. `CommandArgument`,
`CommandOption` and `CommandGroup` derive `Clone`, `Debug`, `PartialEq` and
`Eq`, `CommandGroup` also `Copy`, the two structs are `#[non_exhaustive]`
with public fields, and all three are exported from the crate root.

#### Scenario: Command builders
- **WHEN** a test outside `osq-core` builds `Command::new("say", "Says words", "<words>... [--loud]").in_group(CommandGroup::Inspection).with_argument("<words>...", "the words to say").with_option("--loud", "say them loudly").with_option("-q, --quiet", "say them softly")`
- **THEN** its `group` is `Inspection`, its `arguments` hold one argument `<words>...` with the description `the words to say`, and its `options` hold `--loud` and then `-q, --quiet` with their descriptions

#### Scenario: Command without reference data
- **WHEN** a test builds `Command::new("say", "Says words", "<words>...")`
- **THEN** its `group` is `Other` and its `arguments` and `options` are empty

#### Scenario: Group titles
- **WHEN** a test reads `title()` of each `CommandGroup` in order
- **THEN** it gives `Everyday`, `Setup and running`, `Inspection`, `Plumbing` and `Other`

## MODIFIED Requirements

### Requirement: Feature constructors
`Command`, `Invocation`, `Output`, `FeatureError` and each `FeatureError`
variant SHALL be `#[non_exhaustive]`, so a field or variant added later
touches no feature crate. Code outside `osq-core` SHALL build them through
`Command::new(name, summary, usage)` and the `Command` builders of "Command
reference data", `Invocation::new(root, command, args)`,
`Output::text(text)`, `Output::with_code(text, code)`,
`FeatureError::unknown_command(name)`,
`FeatureError::usage(command, message)` and
`FeatureError::failed(command, message)`, and SHALL read their public fields.
`Output` holds the `text` to print and the `code: i32` the process exits
with: `Output::text` gives the code 0, and `Output::with_code` the code it
is given, for a command that prints its text on stdout and still fails,
as a JSON document of findings does.

#### Scenario: Constructors fill every field
- **WHEN** the constructor call in the row runs in a test outside `osq-core`
- **THEN** the value's public fields hold the row's values:

| Call | Fields |
|---|---|
| `Command::new("say", "Says words", "<words>...")` | `name` `say`, `summary` `Says words`, `usage` `<words>...` |
| `Invocation::new("/p", "say", ["a", "b"])` | `root` `/p`, `command` `say`, `args` `a`, `b` |
| `Output::text("a b")` | `text` `a b` |
| `FeatureError::unknown_command("nope")` | `UnknownCommand` with name `nope` |
| `FeatureError::usage("say", "needs words")` | `Usage` with `command` `say`, `message` `needs words` |
| `FeatureError::failed("fail", "it always fails")` | `Failed` with `command` `fail`, `message` `it always fails` |

#### Scenario: Output exit codes
- **WHEN** the `Output` constructor call in the row runs in a test outside `osq-core`
- **THEN** the output's `text` and `code` hold the row's values:

| Call | `text` | `code` |
|---|---|---|
| `Output::text("a b")` | `a b` | 0 |
| `Output::with_code("bad", 1)` | `bad` | 1 |
| `Output::with_code("odd", 3)` | `odd` | 3 |
