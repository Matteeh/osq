//! The managed blocks `osq init` writes and `osq doctor` checks.
//!
//! The texts and their placement are pure; this module reads no file
//! (ADR 023). The canonical blocks are TypeScript's, copied byte for byte.
//!
//! Implements: rust-core/managed-blocks

/// The marker every managed block opens with.
const START_MARKER: &str = "<!-- OSQ:START -->";
/// The marker every managed block closes with.
const END_MARKER: &str = "<!-- OSQ:END -->";
/// The `.gitattributes` block's opening marker.
const GITATTRIBUTES_START_MARKER: &str = "# OSQ:GITATTRIBUTES:START";
/// The `.gitattributes` block's closing marker.
const GITATTRIBUTES_END_MARKER: &str = "# OSQ:GITATTRIBUTES:END";
/// The project rules block's opening marker.
const RULES_START_MARKER: &str = "<!-- OSQ:RULES:START -->";
/// The project rules block's closing marker.
const RULES_END_MARKER: &str = "<!-- OSQ:RULES:END -->";
/// The traceability block's opening marker.
const TRACEABILITY_START_MARKER: &str = "<!-- OSQ:TRACEABILITY:START -->";
/// The traceability block's closing marker.
const TRACEABILITY_END_MARKER: &str = "<!-- OSQ:TRACEABILITY:END -->";

/// The canonical `AGENTS.md` block.
///
/// Implements: rust-core/managed-blocks
pub const AGENTS_BLOCK: &str = include_str!("managed/agents-block.txt");
/// The canonical `PLANNER.md` block.
///
/// Implements: rust-core/managed-blocks
pub const PLANNER_BLOCK: &str = include_str!("managed/planner-block.txt");
/// The canonical Claude plan command.
///
/// Implements: rust-core/managed-blocks
pub const CLAUDE_PLAN_COMMAND: &str = include_str!("managed/claude-plan-command.txt");
/// The canonical `.gitattributes` line-endings block.
///
/// Implements: rust-core/managed-blocks
pub const GITATTRIBUTES_BLOCK: &str =
    "# OSQ:GITATTRIBUTES:START\n* text=auto\n# OSQ:GITATTRIBUTES:END";

/// The managed files a document can hold a traceability block for.
///
/// Implements: rust-core/managed-blocks
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceabilityFile {
    /// `AGENTS.md`.
    Agents,
    /// `PLANNER.md`.
    Planner,
}

/// The text of a managed file that did not exist.
///
/// Implements: rust-core/managed-blocks
#[must_use]
pub fn managed_file(title: &str, block: &str) -> String {
    format!("# {title}\n\n{block}\n")
}

/// Replaces every osq block with exactly one current canonical block.
///
/// Implements: rust-core/managed-blocks
#[must_use]
pub fn replace_managed_block(content: &str, block: &str) -> String {
    let ranges = marker_ranges(content);
    if ranges.is_empty() {
        let separator = if content.ends_with("\n\n") {
            ""
        } else if content.ends_with('\n') {
            "\n"
        } else {
            "\n\n"
        };
        return format!("{content}{separator}{block}\n");
    }

    let mut result = String::new();
    let mut cursor = 0;
    for (index, (start, end)) in ranges.iter().enumerate() {
        result.push_str(&content[cursor..*start]);
        if index == 0 {
            result.push_str(block);
        }
        cursor = *end;
    }
    result.push_str(&content[cursor..]);
    result
}

/// Locates every removable osq marker range.
///
/// A well-formed pair is removed whole; a stray marker is removed as its own
/// token, so a repair always converges on exactly one canonical block.
///
/// Implements: rust-core/managed-blocks
fn marker_ranges(content: &str) -> Vec<(usize, usize)> {
    let mut markers: Vec<(bool, usize)> = Vec::new();
    for (is_start, marker) in [(true, START_MARKER), (false, END_MARKER)] {
        for (index, _) in content.match_indices(marker) {
            markers.push((is_start, index));
        }
    }
    markers.sort_by_key(|&(_, index)| index);

    let mut ranges = Vec::new();
    let mut open_start: Option<usize> = None;
    for (is_start, index) in markers {
        if is_start {
            if let Some(start) = open_start {
                ranges.push((start, start + START_MARKER.len()));
            }
            open_start = Some(index);
        } else if let Some(start) = open_start {
            ranges.push((start, index + END_MARKER.len()));
            open_start = None;
        } else {
            ranges.push((index, index + END_MARKER.len()));
        }
    }
    if let Some(start) = open_start {
        ranges.push((start, start + START_MARKER.len()));
    }
    ranges.sort_by_key(|&(start, _)| start);
    ranges
}

/// The next `.gitattributes` contents, or none when the block already matches.
///
/// Implements: rust-core/managed-blocks
#[must_use]
pub fn apply_gitattributes_block(content: &str) -> Option<String> {
    if content.is_empty() {
        return Some(format!("{GITATTRIBUTES_BLOCK}\n"));
    }
    let Some((start, end)) = gitattributes_range(content) else {
        return Some(format!("{GITATTRIBUTES_BLOCK}\n\n{content}"));
    };
    if &content[start..end] == GITATTRIBUTES_BLOCK {
        return None;
    }
    Some(format!(
        "{}{GITATTRIBUTES_BLOCK}{}",
        &content[..start],
        &content[end..]
    ))
}

/// The first ordered `.gitattributes` marker pair in `content`, or none.
///
/// Implements: rust-core/managed-blocks
fn gitattributes_range(content: &str) -> Option<(usize, usize)> {
    let start = content.find(GITATTRIBUTES_START_MARKER)?;
    let offset = content[start..].find(GITATTRIBUTES_END_MARKER)?;
    Some((start, start + offset + GITATTRIBUTES_END_MARKER.len()))
}

/// Replaces, inserts, or removes the project rules block in `content`.
///
/// Implements: rust-core/managed-blocks
#[must_use]
pub fn apply_rules_block(content: &str, block: Option<&str>) -> String {
    let range = rules_range(content);
    let Some(block) = block else {
        return match range {
            Some(range) => remove_rules_block(content, range),
            None => content.to_owned(),
        };
    };
    if let Some(range) = range
        && &content[range.0..range.1] == block
    {
        return content.to_owned();
    }
    let base = match range {
        Some(range) => remove_rules_block(content, range),
        None => content.to_owned(),
    };
    insert_rules_block(&base, block)
}

/// The first ordered project rules marker pair in `content`, or none.
///
/// Implements: rust-core/managed-blocks
fn rules_range(content: &str) -> Option<(usize, usize)> {
    let start = content.find(RULES_START_MARKER)?;
    let offset = content[start..].find(RULES_END_MARKER)?;
    Some((start, start + offset + RULES_END_MARKER.len()))
}

/// Deletes one rules range and the one blank line that followed it.
///
/// Implements: rust-core/managed-blocks
fn remove_rules_block(content: &str, (start, end): (usize, usize)) -> String {
    let after = &content[end..];
    let tail = if after.starts_with("\n\n") {
        2
    } else {
        usize::from(after.starts_with('\n'))
    };
    format!("{}{}", &content[..start], &after[tail..])
}

/// Inserts the block before the managed block, or appends it at the end.
///
/// Implements: rust-core/managed-blocks
fn insert_rules_block(content: &str, block: &str) -> String {
    if let Some(index) = content.find(START_MARKER) {
        return format!("{}{block}\n\n{}", &content[..index], &content[index..]);
    }
    let separator = if content.is_empty() || content.ends_with("\n\n") {
        ""
    } else if content.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    format!("{content}{separator}{block}\n")
}

/// The canonical traceability block for `file` and a scope text.
///
/// Implements: rust-core/managed-blocks
#[must_use]
pub fn traceability_block(file: TraceabilityFile, scope: &str) -> String {
    match file {
        TraceabilityFile::Planner => planner_traceability_block(scope),
        TraceabilityFile::Agents => agents_traceability_block(scope),
    }
}

/// The canonical `PLANNER.md` traceability block.
///
/// Implements: rust-core/managed-blocks
fn planner_traceability_block(scope: &str) -> String {
    format!(
        "{TRACEABILITY_START_MARKER}
## Traceability

Traceability covers {scope}.

- Under `## Scenarios` in each task, list the scenarios its tests prove as `- <capability>: <scenario name>`, and scope their test files.
- Give a scenario with more than one case a table of exact inputs and outputs directly under its THEN.
- Put every test that names a modified scenario in its task's scope with `tests.modify: true`; `osq lint` lists them.
- Have exported functions tagged with `@scenario` and `@adr`.
{TRACEABILITY_END_MARKER}"
    )
}

/// The canonical `AGENTS.md` traceability block.
///
/// Implements: rust-core/managed-blocks
fn agents_traceability_block(scope: &str) -> String {
    format!(
        "{TRACEABILITY_START_MARKER}
## Traceability

For {scope}:

- Prove each scenario with `import {{ scenario }} from '@matteeh/osq/testing'` and `scenario('<capability>', '<scenario name>', {{ covers: fn }}, ({{ run, then, each }}) => ...)`, with literal names. Call `fn` only through `run`.
- Take expected values from the scenario's THEN lines and tables, never from running the code.
- Check a table with `each`. Check a rule that holds for every input with a property test inside `then`.
- Tag each exported function you add or change in a doc comment directly above `export function` or `export const <name> = (...) =>`: one `@scenario <capability>: <scenario name>` line per scenario it serves and one `@adr <number>` line per decision it follows.
{TRACEABILITY_END_MARKER}"
    )
}

/// Inserts, replaces, or removes the traceability block in `content`.
///
/// Implements: rust-core/managed-blocks
#[must_use]
pub fn apply_traceability_block(content: &str, block: Option<&str>) -> String {
    let range = traceability_range(content);
    let Some(block) = block else {
        return match range {
            Some(range) => remove_traceability_block(content, range),
            None => content.to_owned(),
        };
    };
    if let Some(range) = range
        && &content[range.0..range.1] == block
    {
        return content.to_owned();
    }
    let base = match range {
        Some(range) => remove_traceability_block(content, range),
        None => content.to_owned(),
    };
    insert_traceability_block(&base, block)
}

/// The first well-formed traceability marker pair in `content`, or none.
///
/// Implements: rust-core/managed-blocks
fn traceability_range(content: &str) -> Option<(usize, usize)> {
    let start = content.find(TRACEABILITY_START_MARKER)?;
    let offset = content[start..].find(TRACEABILITY_END_MARKER)?;
    Some((start, start + offset + TRACEABILITY_END_MARKER.len()))
}

/// Inserts the block after the managed block's end line, or at the end.
///
/// Implements: rust-core/managed-blocks
fn insert_traceability_block(content: &str, block: &str) -> String {
    if let Some(end) = content.find(END_MARKER) {
        let after = end + END_MARKER.len();
        let rest = &content[after..];
        let body = rest.strip_prefix('\n').unwrap_or(rest);
        return format!("{}\n{block}\n{body}", &content[..after]);
    }
    let lead = if content.is_empty() || content.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{content}{lead}{block}\n")
}

/// Removes one traceability range and the newline that insertion added.
///
/// Implements: rust-core/managed-blocks
fn remove_traceability_block(content: &str, (start, end): (usize, usize)) -> String {
    let after = &content[end..];
    let tail = after.strip_prefix('\n').unwrap_or(after);
    format!("{}{tail}", &content[..start])
}
