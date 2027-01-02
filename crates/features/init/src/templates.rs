//! The template bytes `init` writes, embedded from the repository at build time.

/// The `osq.toml` text `init` writes.
pub(crate) const CONFIG_TEMPLATE: &str = include_str!("osq.toml");

/// The commented git settings of [`CONFIG_TEMPLATE`].
const GIT_OFF: &str = "# [vcs]\n# enabled = false\n";

/// The git settings of a project that is a git repository.
const GIT_ON: &str = "[vcs]\nenabled = true\nauthor = \"osq <osq@noreply.invalid>\"\n";

/// The `osq.toml` text for a project, with git on when it is a repository.
///
/// Implements: rust-init/init-git-settings
pub(crate) fn config(repository: bool) -> String {
    if repository {
        CONFIG_TEMPLATE.replacen(GIT_OFF, GIT_ON, 1)
    } else {
        CONFIG_TEMPLATE.to_owned()
    }
}

/// The start of opencode's agent for tasks, before the managed block.
pub(crate) const OPENCODE_CODER: &str = include_str!("opencode/coder.txt");

/// Opencode's agent for plans.
pub(crate) const OPENCODE_PLANNER: &str = include_str!("opencode/planner.txt");

/// The decisions folder's README.
pub(crate) const DECISIONS_README: &str = include_str!("../../../../templates/decisions/README.md");

/// The starter ADR written when no other ADR exists.
pub(crate) const DECISIONS_STARTER: &str =
    include_str!("../../../../templates/decisions/000-how-this-project-is-built.md");

/// The schema files, as their root-relative path and text.
pub(crate) const SCHEMA_FILES: [(&str, &str); 6] = [
    (
        "openspec/config.yaml",
        include_str!("../../../../templates/openspec/config.yaml"),
    ),
    (
        "openspec/schemas/osq/schema.yaml",
        include_str!("../../../../templates/openspec/schemas/osq/schema.yaml"),
    ),
    (
        "openspec/schemas/osq/README.md",
        include_str!("../../../../templates/openspec/schemas/osq/README.md"),
    ),
    (
        "openspec/schemas/osq/templates/proposal.md",
        include_str!("../../../../templates/openspec/schemas/osq/templates/proposal.md"),
    ),
    (
        "openspec/schemas/osq/templates/spec.md",
        include_str!("../../../../templates/openspec/schemas/osq/templates/spec.md"),
    ),
    (
        "openspec/schemas/osq/templates/tasks.md",
        include_str!("../../../../templates/openspec/schemas/osq/templates/tasks.md"),
    ),
];
