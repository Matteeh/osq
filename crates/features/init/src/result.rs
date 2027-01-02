//! What one scaffold run created, kept, refreshed or updated.

use std::fmt::Write as _;

/// The paths and updates one scaffold run reports.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Scaffold {
    /// Folders the run made, in creation order.
    pub(crate) created_dirs: Vec<String>,
    /// Files the run made, in creation order.
    pub(crate) created_files: Vec<String>,
    /// Files the run left as they were.
    pub(crate) existing_files: Vec<String>,
    /// Files the run overwrote from a template.
    pub(crate) refreshed_files: Vec<String>,
    /// Refreshed files that already matched their template.
    pub(crate) current_files: Vec<String>,
    /// Whether the project rules block changed `AGENTS.md`.
    pub(crate) updated_project_rules: bool,
    /// Whether the run wrote `.gitattributes`.
    pub(crate) updated_gitattributes: bool,
}

impl Scaffold {
    /// The text `init` prints for this run.
    ///
    /// Implements: rust-init/init-scaffold
    pub(crate) fn output(&self) -> String {
        let mut text = String::new();
        for dir in &self.created_dirs {
            let _ = writeln!(text, "  created  {dir}/");
        }
        for file in &self.created_files {
            let _ = writeln!(text, "  created  {file}");
        }
        for file in &self.existing_files {
            let _ = writeln!(text, "  exists   {file}");
        }
        for file in &self.refreshed_files {
            let _ = writeln!(text, "  refreshed {file}");
        }
        for file in &self.current_files {
            let _ = writeln!(text, "  current   {file}");
        }
        text.push_str("  updated  AGENTS.md (refreshed managed block)\n");
        if self.updated_project_rules {
            text.push_str("  updated  AGENTS.md (project rules)\n");
        }
        if self.updated_gitattributes {
            text.push_str("  updated  .gitattributes (line endings)\n");
        }
        text.push_str(
            "\nosq initialized successfully.\n\n\
             Next:\n\
             1. In osq.toml, name who plans and who builds: [planner] and [executor].\n\
             2. Run osq init again when one of them is opencode, then osq doctor.\n\
             3. Commit the new files, run osq server start and open the address it prints.\n",
        );
        text
    }
}
