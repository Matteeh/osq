# Spec Delta: rust-storage

## ADDED Requirements

### Requirement: Stored files
Storage SHALL give every file of a change or a project for a copy that leaves
osq. `StoredFile` holds `path: String`, with `/` between names, and
`bytes: Vec<u8>`. It is exported from the crate root and derives `Clone`,
`Debug`, `PartialEq` and `Eq`.

- `stored_change_files(folder: &Path) -> Result<Vec<StoredFile>, StateFileError>` gives every file under the change folder by its path in it, sorted by path.
- `stored_project_files(project: &Path) -> Result<Vec<StoredFile>, StateFileError>` gives `openspec/queue.md` and every file under `openspec/.run/` by its path in the project, sorted by path. Both may be missing.

Neither gives what belongs to a run on this machine: `delivery.lock`, `logs`,
`output`, `running` and `.gitignore` directly in the change's own `.run/`, or in
`openspec/.run/`. A `.run/` further down, as in a fixture, is given whole. A
folder or file that cannot be read is the error.

#### Scenario: Every file of a change
- **WHEN** a test asks for the files of a change that has a proposal, an approval, a dead patch that is no text, an event file, a result, a log and a running record under `fixture/a/.run/`, and one file at each place the requirement leaves out
- **THEN** it gets the first seven with their bytes, sorted by path, and none of the others

#### Scenario: Every file of a project
- **WHEN** a test asks an empty project, then one with a queue, then one that also has `openspec/.run/queue-approval.md`, `openspec/.run/logs/1.log` and a change
- **THEN** it gets nothing, then the queue, then the approval and the queue

#### Scenario: Files that cannot be read
- **WHEN** a test asks for the files of a change folder that is not there, and of one with a link to nothing
- **THEN** each error names the folder or the link

#### Scenario: The whole archive comes back
- **WHEN** the corpus test asks for the files of every archived change of this repository
- **THEN** every file that git tracks there comes back with its bytes, except old `delivery.lock` files
