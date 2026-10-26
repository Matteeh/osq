//! The template bytes `init` writes, embedded from the repository at build time.

/// The `osq.toml` text `init` writes.
pub(crate) const CONFIG_TEMPLATE: &str = include_str!("osq.toml");

/// TypeScript's `DEFAULT_ENV_EXAMPLE`, byte for byte.
pub(crate) const ENV_EXAMPLE: &str = include_str!("../../../../templates/.env.example");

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
