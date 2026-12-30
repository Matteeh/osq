## ADDED Requirements

### Requirement: Plan files
The storage kernel SHALL list, read, write and delete the files of one change
folder that belong to its plan, with `list_plan_files(folder) ->
Result<Vec<String>, PlanFileError>`, `read_plan_file(folder, path) ->
Result<String, PlanFileError>`, `write_plan_file(folder, path, text)` and
`delete_plan_file(folder, path)`, both `-> Result<(), PlanFileError>`. A path
is relative to the folder, with `/` between its parts.

- A path SHALL be refused as `PlanFileError::Outside` before anything is
  read or written when it holds a backslash or a NUL, when a part is empty,
  `.` or `..`, when its first part is `.run` in any case, or when a part
  that exists leads, through a link, out of the folder or nowhere.
- `list_plan_files` SHALL give every regular file, sorted by path, links and
  the folder's own `.run/` left out.
- `read_plan_file` SHALL give the text unchanged. `write_plan_file` SHALL
  make missing folders and write as "Durable write" says.

`PlanFileError` SHALL display as `path outside the change folder: <path>`
for `Outside`, `file not found: <path>` for `Missing`, and `<path>:
<error>` for `Io`, any other failure. `awaits_approval(folder) -> bool`
SHALL say whether the folder has no `.run/approved`.

#### Scenario: Plan files round trip
- **WHEN** a test writes `tasks/2.md` with 500,000 `å`, an empty `specs/a/spec.md` and `tasks/.run/x` in a change folder that holds `proposal.md`, a link `link.md` to it and `.run/manifest.json`, lists the folder, reads, writes `tasks/2.md` again and deletes it
- **THEN** the list is `proposal.md`, `specs/a/spec.md`, `tasks/.run/x`, `tasks/2.md`; every read gives the text last written, and `link.md` the proposal's; and after the delete, reading and deleting `tasks/2.md` give `file not found: tasks/2.md`

#### Scenario: Paths outside the plan
- **WHEN** a test reads, writes and deletes each path below in a folder with an approval, `escape`, a link to the folder `beside` next to it, `out.md`, a link to a file in `beside`, and `dangling.md`, a link to a missing file there
- **THEN** each call gives `path outside the change folder: <path>`, and nothing in either folder changes:

| Path |
|---|
| an empty text |
| `.` |
| `../beside/x.md` |
| `/tmp/x.md` |
| `tasks/../../beside/x.md` |
| `tasks//1.md` |
| `tasks/` |
| `a\b.md` |
| `a<NUL>b.md` |
| `.run/approved` |
| `.RUN/approved` |
| `escape/x.md` |
| `escape/new.md` |
| `out.md` |
| `dangling.md` |

#### Scenario: Plan files that cannot be used
- **WHEN** a test reads a file that is not UTF-8, writes and deletes `tasks`, a folder, writes `proposal.md/x`, and lists a folder that does not exist
- **THEN** each fails with a text that starts with the path and `: `

#### Scenario: A change that waits
- **WHEN** a test asks `awaits_approval` of a change folder before and after `.run/approved` is written
- **THEN** it is true, then false
