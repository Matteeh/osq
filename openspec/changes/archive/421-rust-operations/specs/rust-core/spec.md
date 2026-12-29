## ADDED Requirements

### Requirement: Access
`osq-core` SHALL hold `Access`, the four levels of ADR 034 section 3 that
say who may use a command or an operation through a server: `Read`, anyone
who reaches it; `Plan`, also a planner; `Human`, only a person's tap or
forwarded command; and `Local`, nobody. `Access::default()` SHALL be
`Local`. `Command` and `Operation` SHALL each hold a public `access`, which
their `new` sets to the default and their builder `with_access(access)`
sets, so what names no access is never reached through a server.

#### Scenario: Access is closed by default
- **WHEN** a test outside `osq-core` reads the `access` of the row's value
- **THEN** it is the row's level:

| Value | Level |
|---|---|
| `Access::default()` | `Local` |
| `Command::new("land", "Lands a change", "<id>")` | `Local` |
| the same command with `with_access(Access::Human)` | `Human` |
| `Operation::new("graph", "Every change")` | `Local` |
| the same operation with `with_access(Access::Plan)` | `Plan` |

### Requirement: Operations
`osq-core` SHALL hold, in its `operation` module and with no IO, the plain
data of ADR 034 section 2, exported from the crate root and naming no
transport:

- `Operation`, with the public fields `name`, `summary`, `access`,
  `path: Option<String>`, its path under a server's `/api/`, such as
  `changes/{change}`, and `inputs: Vec<OperationInput>`. `Operation::new(name,
  summary)` gives no path and no inputs; the builder `at_path(path)` sets
  the path and `with_input(name, description)` appends an
  `OperationInput { name, description }`.
- `Call`, one call of an operation, with `root: PathBuf`, `operation:
  String` and `input: serde_json::Value`, an object with one member per
  input, built with `Call::new(root, operation, input)`.
- `Reply`, what an operation gives, with `document: serde_json::Value`,
  built with `Reply::json(document)`.

All four structs SHALL be `#[non_exhaustive]` and derive `Clone`, `Debug`,
`PartialEq` and `Eq`. `Call` and `Reply` SHALL also derive `Serialize` and
`Deserialize`, so both can cross a process.

#### Scenario: Operation values
- **WHEN** a test outside `osq-core` builds `Operation::new("graph", "Every change and how they depend")`, `Operation::new("greet", "Greets by name").with_access(Access::Read).at_path("greetings/{name}").with_input("name", "who to greet")`, `Call::new("/p", "greet", json!({ "name": "ada" }))` and `Reply::json(json!([1]))`
- **THEN** the first operation holds its name and summary, no path and no inputs; the second holds the path `greetings/{name}` and one input `name` described `who to greet`; and the call and the reply hold what they were given

#### Scenario: Calls and replies serialize
- **WHEN** the call above and `Reply::json(json!({ "greeting": "hello ada" }))` are written as JSON and read back
- **THEN** the JSON is `{"root":"/p","operation":"greet","input":{"name":"ada"}}` and `{"document":{"greeting":"hello ada"}}`, and each value read back equals the one written

### Requirement: Feature operations
The `Feature` trait SHALL gain two methods with defaults, so a feature that
offers no operation does not change: `operations(&self) -> Vec<Operation>`,
none by default, and `call(&self, call: &Call) -> Result<Reply,
FeatureError>`, by default `FeatureError::unknown_operation` with the call's
operation. The trait SHALL stay object safe.

#### Scenario: Operation defaults
- **WHEN** a test feature implements only `name`, `commands` and `run`
- **THEN** its `operations` is empty, and its `call` of `greet` gives `FeatureError::unknown_operation("greet")`

#### Scenario: A feature answers an operation
- **WHEN** that feature and a second one, `greeter`, which lists the operation `greet` and answers with the call's `name`, are held in that order as a `Vec<Box<dyn Feature>>`, and `greet` is called on the first feature that lists it
- **THEN** that feature is `greeter`; with the input `{"name":"ada"}` it gives the document `{"greeting":"hello ada"}`, and with `{}` its own `FeatureError::not_found("nobody to greet")`

### Requirement: Operation errors
`FeatureError` SHALL also be `UnknownOperation` with the operation's name,
for an operation the feature does not offer; `NotFound` with a message, for
a call that asks for what does not exist; and `Conflict` with a message, for
a call that cannot be answered as things stand, such as a selector two
changes match. They are built with `FeatureError::unknown_operation(name)`,
`FeatureError::not_found(message)` and `FeatureError::conflict(message)`,
each variant is `#[non_exhaustive]`, and `stderr()` is empty for each.

#### Scenario: Operation error text
- **WHEN** the error in the row is displayed
- **THEN** it reads the row's text:

| Error | Text |
|---|---|
| `FeatureError::unknown_operation("greet")` | `unknown operation: greet` |
| `FeatureError::not_found("no change matches 7")` | `no change matches 7` |
| `FeatureError::conflict("two changes match 7")` | `two changes match 7` |
