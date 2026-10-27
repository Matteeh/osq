## MODIFIED Requirements

### Requirement: Lint lookup
`lint` SHALL find the change of each id it is given, in order, among the
active entries rust-storage's `list_changes` gives for the root, in that
order, with rust-storage `find_change` with `slug` false and the active
location, as rust-storage "Change id lookup" says: a folder matches when
rust-core `parse_change_id` reads the id into an id that names the folder,
as rust-core "Change ids" says, and an id it refuses matches no folder. The
first match is the change. The first id with no match fails `lint` with the
`find_change` error's display, rust-core "Change not found"'s text for the
id as given, and `lint` then checks no change and reads no spec. When
`parse_change_id` refuses that first id, the message SHALL instead be the
`ChangeIdError`'s display.

#### Scenario: Lint finds no change
- **WHEN** `lint` runs with the row's query on the lint fixture project, `crates/features/lint/tests/fixtures/lint-project/`
- **THEN** it gives a `Failed` error for the command `lint` with the message `no change matches "<query>"; give the change's number, such as 7 or 007, or its full folder name`, where `<query>` is the row's query as given:

| Query |
|---|
| `9` |
| `0` |
| `clean` |
| `x1` |

#### Scenario: Lint stops at a missing id
- **WHEN** `lint` runs with the args `1`, `9` on the lint fixture project
- **THEN** it gives a `Failed` error for the command `lint` with the message `no change matches "9"; give the change's number, such as 7 or 007, or its full folder name` and no other text

#### Scenario: Lint refuses an id that is not a change id
- **WHEN** `lint` runs with the row's args on the lint fixture project
- **THEN** it gives a `Failed` error for the command `lint` with the row's message and no other text:

| Args | Message |
|---|---|
| `1]` | `"1]" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |
| `1`, `0O1` | `"0O1" is not a change id; give the change's number, such as 7 or 007, or its full folder name` |
| `001-clean-x` | `no change matches "001-clean-x"; give the change's number, such as 7 or 007, or its full folder name` |

### Requirement: Lint JSON
With `--json`, `lint` SHALL return, in place of its lines, the document
TypeScript's `buildLintJson` builds, written on one line as
`JSON.stringify` writes it, followed by a newline:
`{"valid":<valid>,"changes":[<change>,...],"repository":[<finding>,...]}`,
each change being `{"change":"<folder>","valid":<valid>,"findings":[<finding>,...]}`
and each finding
`{"severity":"<severity>","file":"<file>","requirement":<requirement>,"section":<section>,"message":"<message>"}`,
with the keys in that order, `null` for a missing requirement or section,
and strings escaped as `serde_json` writes a string. A change is valid
when it has no error, and the document when every checked change is.
`changes` holds every checked change in order with its findings in the
order "Lint findings" gives them, and `repository` holds the run's
repository findings, with or without `--repository`. The fields of a
finding come from its source:

| Source | `severity` | `file` | `requirement` | `section` |
|---|---|---|---|---|
| proposal, task, entry or banned word finding | its severity | its file | `null` | its section |
| `SpecFinding` | `error` | `<file>:<line>`, the file relative to the root | its requirement | `null` |
| merge refusal | `error` | the file, relative to the root | `null` | `null` |
| link gate finding | `error` | the `Finding`'s location, or its node when it has none, as its display writes them | `null` | `null` |

The `message` is the finding's message, the refusal, or the `Finding`'s
message. A valid document SHALL be returned as `Output::text`, and an
invalid one as `Output::with_code` with the code 1, so the document is on
stdout either way. A failure before the document, such as an unknown
flag, a missing id or a check that cannot run, is the `FeatureError` the
other lint requirements name.

#### Scenario: Lint JSON documents
- **WHEN** `lint` runs with the row's args on the row's root. The fixture is the lint fixture project, the empty root a new scratch root that holds no `openspec/` folder, and the rules copy a new scratch copy of the lint fixture project with the files of the last row of "Banned word warnings" written over it
- **THEN** it returns an output whose text is the bytes of the row's golden under `crates/features/lint/tests/golden/`, copies of the files of the same names under `openspec/changes/334-rust-lint-json-repository/golden/`, which `print-lint-goldens.mjs.txt` there printed with TypeScript's `buildLintJson`, and whose code is the row's code:

| Args | Root | Golden | Code |
|---|---|---|---|
| `--json`, `1` | fixture | `json-clean.json` | 0 |
| `--json`, `3` | fixture | `json-dangling.json` | 1 |
| `4`, `--json` | fixture | `json-merge.json` | 1 |
| `--json`, `--repository`, `2` | fixture | `json-bad-delta.json` | 1 |
| `--json`, `1`, `5` | fixture | `json-several.json` | 1 |
| `--json`, `1` | rules copy | `json-rules.json` | 1 |
| `--json` | empty root | `json-empty.json` | 0 |

#### Scenario: Lint JSON failures
- **WHEN** `lint` runs with the args `--json`, `9` on the lint fixture project
- **THEN** it gives a `Failed` error for the command `lint` with the message `no change matches "9"; give the change's number, such as 7 or 007, or its full folder name`
