## REMOVED Requirements

### Requirement: Scope files
**Reason**: `scope_files` moves to the specs kernel, next to the
`scope_covers_path` it is built on, so features that need only it stop
depending on the loop kernel.
**Migration**: call `osq_kernel_specs::scope_files`; rust-specs "Scope
files" holds the same rule and table.
