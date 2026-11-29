//! The proposal edits a generated capability move makes.
//!
//! Only the frontmatter keys `generated` and `creates` change; every other
//! frontmatter line is kept byte for byte, where TypeScript reprints the whole
//! frontmatter with the `yaml` package. The `## Generated` section is replaced
//! in place and always ends the proposal.

use osq_kernel_specs::{js_trim, parse_frontmatter};
use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

use crate::map::non_empty_string;

/// The kind of capability move a generated proposal records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalKind {
    /// Every requirement moves to one new capability.
    Rename,
    /// The map's requirements move to their targets.
    Split,
}

impl ProposalKind {
    /// The word the `generated.kind` key holds.
    ///
    /// Implements: rust-capability/generated-proposal-edit
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rename => "rename",
            Self::Split => "split",
        }
    }
}

/// One `{ name, group }` entry the edit writes into `creates`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalCreate {
    /// The new capability's name.
    pub name: String,
    /// The new capability's group.
    pub group: String,
}

/// Everything the `## Generated` section and the frontmatter need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalEdit {
    /// The kind of move.
    pub kind: ProposalKind,
    /// The capability the move takes requirements from.
    pub from: String,
    /// The move's targets, in order.
    pub to: Vec<String>,
    /// One entry per new target, in order.
    pub creates: Vec<ProposalCreate>,
    /// The paths the generator wrote, relative to the change folder.
    pub written: Vec<String>,
    /// The files outside the specs that name `from`.
    pub naming: Vec<String>,
}

/// An existing `creates` entry, as the frontmatter wrote it.
enum ExistingCreate {
    /// A bare name.
    Scalar(String),
    /// A mapping with a name and an optional group.
    Mapping {
        /// The entry's `name`.
        name: String,
        /// The entry's `group`, when it has one.
        group: Option<String>,
    },
}

/// One YAML key, for looking a field up in a parsed mapping.
fn key(text: &str) -> Yaml {
    Yaml::String(text.to_string())
}

/// True for JavaScript's `\s`: whitespace except U+0085, plus U+FEFF.
fn is_js_whitespace(c: char) -> bool {
    (c.is_whitespace() && c != '\u{0085}') || c == '\u{feff}'
}

/// Trims JavaScript whitespace from the end.
fn rtrim(text: &str) -> &str {
    text.trim_end_matches(is_js_whitespace)
}

/// Splits a document into its frontmatter text and its body.
///
/// The frontmatter text excludes the newline before the closing `---` and the
/// delimiters themselves.
fn split_document(content: &str) -> Option<(&str, &str)> {
    let rest = content
        .strip_prefix("---\n")
        .or_else(|| content.strip_prefix("---\r\n"))?;
    let (start, after) = rest.match_indices("\n---").find_map(|(index, _)| {
        let after = rest.get(index..)?.strip_prefix("\n---")?;
        (after.is_empty() || after.starts_with('\n') || after.starts_with("\r\n"))
            .then_some((index, after))
    })?;
    let body = after
        .strip_prefix("\r\n")
        .or_else(|| after.strip_prefix('\n'))
        .unwrap_or(after);
    let front = rest[..start].strip_suffix('\r').unwrap_or(&rest[..start]);
    Some((front, body))
}

/// The top-level key a frontmatter line opens, if it opens one.
fn key_line(line: &str) -> Option<&str> {
    if line.starts_with([' ', '\t', '-']) {
        return None;
    }
    let (name, _) = line.split_once(':')?;
    if name.is_empty() { None } else { Some(name) }
}

/// True for a frontmatter line that continues the block above it.
fn is_block_continuation(line: &str) -> bool {
    line.is_empty() || line.starts_with([' ', '-'])
}

/// Replaces the block of a top-level key in place, returning whether it existed.
fn replace_block(lines: &mut Vec<String>, name: &str, block: &[String]) -> bool {
    let Some(start) = lines.iter().position(|line| key_line(line) == Some(name)) else {
        return false;
    };
    let end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| !is_block_continuation(line))
        .map_or(lines.len(), |(index, _)| index);
    lines.splice(start..end, block.iter().cloned());
    true
}
/// Reads one existing `creates` entry, or none when it cannot be written back.
fn existing_create(item: &Yaml) -> Option<ExistingCreate> {
    match item {
        Yaml::String(text) => Some(ExistingCreate::Scalar(js_trim(text).to_string())),
        Yaml::Hash(map) => {
            let name = map.get(&key("name")).and_then(non_empty_string)?;
            let group = map.get(&key("group")).and_then(non_empty_string);
            Some(ExistingCreate::Mapping { name, group })
        }
        _ => None,
    }
}

/// The two lines a `{ name, group }` `creates` entry writes.
fn mapping_lines(name: &str, group: &str) -> Vec<String> {
    vec![format!("  - name: {name}"), format!("    group: {group}")]
}

/// The lines of the `creates` block, replacing matching entries in place.
fn creates_lines(existing: &Hash, edit: &ProposalEdit) -> Vec<String> {
    let wanted: Vec<(&str, &str)> = edit
        .creates
        .iter()
        .map(|entry| (entry.name.as_str(), entry.group.as_str()))
        .collect();
    let mut used = vec![false; wanted.len()];
    let mut entries: Vec<Vec<String>> = Vec::new();
    if let Some(Yaml::Array(items)) = existing.get(&key("creates")) {
        for item in items {
            match existing_create(item) {
                Some(ExistingCreate::Scalar(name)) => {
                    if let Some(index) = wanted.iter().position(|(wanted, _)| *wanted == name) {
                        entries.push(mapping_lines(wanted[index].0, wanted[index].1));
                        used[index] = true;
                    } else {
                        entries.push(vec![format!("  - {name}")]);
                    }
                }
                Some(ExistingCreate::Mapping { name, group }) => {
                    if let Some(index) = wanted.iter().position(|(wanted, _)| *wanted == name) {
                        entries.push(mapping_lines(wanted[index].0, wanted[index].1));
                        used[index] = true;
                    } else if let Some(group) = group {
                        entries.push(mapping_lines(&name, &group));
                    } else {
                        entries.push(vec![format!("  - name: {name}")]);
                    }
                }
                None => {}
            }
        }
    }
    for (index, (name, group)) in wanted.iter().enumerate() {
        if !used[index] {
            entries.push(mapping_lines(name, group));
        }
    }
    if entries.is_empty() {
        return vec!["creates: []".to_string()];
    }
    let mut lines = vec!["creates:".to_string()];
    for entry in entries {
        lines.extend(entry);
    }
    lines
}

/// The lines of the `generated` block.
fn generated_lines(edit: &ProposalEdit) -> Vec<String> {
    let mut lines = vec![
        "generated:".to_string(),
        format!("  kind: {}", edit.kind.as_str()),
        format!("  from: {}", edit.from),
    ];
    if edit.to.is_empty() {
        lines.push("  to: []".to_string());
    } else {
        lines.push("  to:".to_string());
        for target in &edit.to {
            lines.push(format!("    - {target}"));
        }
    }
    lines
}

/// True for a `## Generated` heading line.
fn is_generated_heading(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("##") else {
        return false;
    };
    let Some(first) = rest.chars().next() else {
        return false;
    };
    is_js_whitespace(first) && rtrim(rest.trim_start_matches(is_js_whitespace)) == "Generated"
}

/// True for a `##` heading line.
fn is_section_heading(line: &str) -> bool {
    line.strip_prefix("##")
        .and_then(|rest| rest.chars().next())
        .is_some_and(is_js_whitespace)
}

/// Replaces any earlier `## Generated` section and ends the body with the new one.
fn with_generated_section(body: &str, section: &str) -> String {
    let lines: Vec<&str> = body.split('\n').collect();
    let kept: Vec<&str> = match lines.iter().position(|line| is_generated_heading(line)) {
        None => lines,
        Some(start) => {
            let end = lines
                .iter()
                .enumerate()
                .skip(start + 1)
                .find(|(_, line)| is_section_heading(line))
                .map_or(lines.len(), |(index, _)| index);
            let mut kept = lines[..start].to_vec();
            kept.extend_from_slice(&lines[end..]);
            kept
        }
    };
    let joined = kept.join("\n");
    let text = rtrim(&joined);
    if text.is_empty() {
        format!("{section}\n")
    } else {
        format!("{text}\n\n{section}\n")
    }
}

/// The lines of a bullet list of backticked paths, or `None` when empty.
fn bullets(paths: &[String]) -> String {
    if paths.is_empty() {
        return "None".to_string();
    }
    paths
        .iter()
        .map(|path| format!("- `{path}`"))
        .collect::<Vec<String>>()
        .join("\n")
}

/// The full `## Generated` section, ending without a trailing newline.
fn generated_section(edit: &ProposalEdit) -> String {
    [
        "## Generated".to_string(),
        String::new(),
        format!(
            "`osq capability {}` wrote these files; run it again instead of editing them:",
            edit.kind.as_str()
        ),
        String::new(),
        bullets(&edit.written),
        String::new(),
        format!(
            "Files outside the specs that name {}, for this change's tasks:",
            edit.from
        ),
        String::new(),
        bullets(&edit.naming),
    ]
    .join("\n")
}

/// The capability names an earlier `generated` field names, `from` then each `to`.
///
/// Implements: rust-capability/generated-proposal-edit
#[must_use]
pub fn read_generated_names(content: &str) -> Vec<String> {
    let Ok(frontmatter) = parse_frontmatter(content) else {
        return Vec::new();
    };
    let Some(Yaml::Hash(generated)) = frontmatter.data.get(&key("generated")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    if let Some(Yaml::String(from)) = generated.get(&key("from")) {
        names.push(from.clone());
    }
    if let Some(Yaml::Array(to)) = generated.get(&key("to")) {
        for target in to {
            if let Yaml::String(name) = target {
                names.push(name.clone());
            }
        }
    }
    names
}

/// Edits a proposal: sets `generated`, merges `creates`, and ends with the
/// `## Generated` section.
///
/// # Errors
///
/// Returns `proposal.md has no frontmatter` when the document has none.
///
/// Implements: rust-capability/generated-proposal-edit
pub fn edit_generated_proposal(content: &str, edit: &ProposalEdit) -> Result<String, String> {
    let (front, body) = split_document(content).ok_or_else(no_frontmatter)?;
    let existing = parse_frontmatter(content)
        .map(|frontmatter| frontmatter.data)
        .unwrap_or_default();
    let mut lines: Vec<String> = if front.is_empty() {
        Vec::new()
    } else {
        front.split('\n').map(ToString::to_string).collect()
    };
    let creates = creates_lines(&existing, edit);
    let had_creates = replace_block(&mut lines, "creates", &creates);
    let generated = generated_lines(edit);
    let had_generated = replace_block(&mut lines, "generated", &generated);
    if !had_generated {
        lines.extend(generated);
    }
    if !had_creates {
        lines.extend(creates);
    }
    let frontmatter = if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    };
    let section = generated_section(edit);
    Ok(format!(
        "---\n{frontmatter}---\n{}",
        with_generated_section(body, &section)
    ))
}

/// The refusal for a document with no frontmatter.
fn no_frontmatter() -> String {
    "proposal.md has no frontmatter".to_string()
}
