# Spec Delta: rust-storage

## ADDED Requirements

### Requirement: Plan file sets
The storage kernel SHALL move every file of a plan at once.
`read_plan_files(folder) -> Result<BTreeMap<String, String>, PlanFileError>`
gives the text of each file that `list_plan_files` lists, by its path.
`replace_plan_files(folder, files)` makes the plan of a folder that exists
exactly those files. It SHALL refuse every path that "Plan files" refuses
before it writes anything, write all files before it deletes one that `files`
leaves out, and never touch the folder's own `.run/`.

#### Scenario: A whole plan replaced
- **WHEN** a change folder holds `proposal.md`, `tasks/1.md` and `.run/manifest.json`, a test reads its files, and replaces them with another `proposal.md` and `specs/a/spec.md`
- **THEN** the read gives the two plan files, a second read gives exactly the two new ones, and `.run/manifest.json` is still there

#### Scenario: A refused path changes nothing
- **WHEN** a test replaces the files of such a folder with `a.md` and the path `../x`, `tasks/../../x`, `.run/approved`, `/x`, `zz/` or an empty one
- **THEN** each call gives `Outside` with that path, and the folder's files are as before

#### Scenario: A plan without a folder
- **WHEN** a test reads and replaces the files of a folder that does not exist
- **THEN** both fail, and the folder still does not exist
