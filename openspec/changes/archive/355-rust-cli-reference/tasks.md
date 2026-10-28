# Tasks

## 1. Command data

- [x] 1. When a feature lists a command, core lets it give the command's group, arguments and options with their descriptions

## 2. Reference JSON

- [x] 2. When the Rust CLI gets --help --json, it prints every registered command with its group, arguments and options as one JSON document

## 3. Feature data

- [x] 3. When the plan, approve, run and archive features list their commands, each carries its group, arguments and options
- [x] 4. When the land, inbox, report and show features list their commands, each carries its group, arguments and options
- [x] 5. When the lint, doctor, retry, manual and init features list their commands, each carries its group, arguments and options

## 4. Proof and docs

- [x] 6. When the registered features' commands are read, a test proves the reference table and that each listed option is accepted
- [x] 7. When the osq on the path prints the Rust command list as JSON, the docs script writes the CLI reference page from it
