//! Proves the managed blocks and their pure placement functions.

use osq_core::{
    AGENTS_BLOCK, CLAUDE_PLAN_COMMAND, GITATTRIBUTES_BLOCK, PLANNER_BLOCK, TraceabilityFile,
    apply_gitattributes_block, apply_rules_block, apply_traceability_block, managed_file,
    replace_managed_block, traceability_block,
};

/// The managed block's opening marker.
const START: &str = "<!-- OSQ:START -->";
/// The managed block's closing marker.
const END: &str = "<!-- OSQ:END -->";
/// The `.gitattributes` block's opening marker.
const GITATTR_START: &str = "# OSQ:GITATTRIBUTES:START";
/// The `.gitattributes` block's closing marker.
const GITATTR_END: &str = "# OSQ:GITATTRIBUTES:END";
/// The project rules block's opening marker.
const RULES_START: &str = "<!-- OSQ:RULES:START -->";
/// The project rules block's closing marker.
const RULES_END: &str = "<!-- OSQ:RULES:END -->";
/// The project rules block the table uses.
const RULES: &str =
    "<!-- OSQ:RULES:START -->\n## Project rules\n\n- R. ADR 001\n<!-- OSQ:RULES:END -->";
/// The planner traceability block for the scope `alpha, beta`.
const PLANNER_TRACE: &str = "<!-- OSQ:TRACEABILITY:START -->\n## Traceability\n\nTraceability covers alpha, beta.\n\n- Under `## Scenarios` in each task, list the scenarios its tests prove as `- <capability>: <scenario name>`, and scope their test files.\n- Give a scenario with more than one case a table of exact inputs and outputs directly under its THEN.\n- Put every test that names a modified scenario in its task's scope with `tests.modify: true`; `osq lint` lists them.\n- Have exported functions tagged with `@scenario` and `@adr`.\n<!-- OSQ:TRACEABILITY:END -->";
/// The agents traceability block for the scope `alpha, beta`.
const AGENTS_TRACE: &str = "<!-- OSQ:TRACEABILITY:START -->\n## Traceability\n\nFor alpha, beta:\n\n- Prove each scenario with `import { scenario } from '@matteeh/osq/testing'` and `scenario('<capability>', '<scenario name>', { covers: fn }, ({ run, then, each }) => ...)`, with literal names. Call `fn` only through `run`.\n- Take expected values from the scenario's THEN lines and tables, never from running the code.\n- Check a table with `each`. Check a rule that holds for every input with a property test inside `then`.\n- Tag each exported function you add or change in a doc comment directly above `export function` or `export const <name> = (...) =>`: one `@scenario <capability>: <scenario name>` line per scenario it serves and one `@adr <number>` line per decision it follows.\n<!-- OSQ:TRACEABILITY:END -->";

/// Expands the table's placeholders in one expected text.
fn expand(text: &str, trace: &str) -> String {
    text.replace("<agents>", AGENTS_BLOCK)
        .replace("<planner>", PLANNER_BLOCK)
        .replace("<command>", CLAUDE_PLAN_COMMAND)
        .replace("<G>", GITATTRIBUTES_BLOCK)
        .replace("<GS>", GITATTR_START)
        .replace("<GE>", GITATTR_END)
        .replace("<rules>", RULES)
        .replace("<RS>", RULES_START)
        .replace("<RE>", RULES_END)
        .replace("<S>", START)
        .replace("<E>", END)
        .replace("<trace>", trace)
}

/// One row of "Managed block replacement".
struct ReplaceRow {
    /// The row's name, for the assertion message.
    name: &'static str,
    /// The row's content, or none for the missing-file row.
    content: Option<&'static str>,
    /// The expected text.
    expected: &'static str,
}

/// The rows of "Managed block replacement", in table order.
const REPLACE_ROWS: &[ReplaceRow] = &[
    ReplaceRow {
        name: "none",
        content: None,
        expected: "# AGENTS\n\n<agents>\n",
    },
    ReplaceRow {
        name: "empty",
        content: Some(""),
        expected: "\n\n<agents>\n",
    },
    ReplaceRow {
        name: "x",
        content: Some("x"),
        expected: "x\n\n<agents>\n",
    },
    ReplaceRow {
        name: "x-newline",
        content: Some("x\n"),
        expected: "x\n\n<agents>\n",
    },
    ReplaceRow {
        name: "x-two-newlines",
        content: Some("x\n\n"),
        expected: "x\n\n<agents>\n",
    },
    ReplaceRow {
        name: "pair-keeps-tail",
        content: Some("a\n<S>\nold\n<E>\nb"),
        expected: "a\n<agents>\nb",
    },
    ReplaceRow {
        name: "stray-markers",
        content: Some("<E>\nTop.\n<S>\na\n<S>\nb\n<E>\nTail"),
        expected: "<agents>\nTop.\n\na\n\nTail",
    },
    ReplaceRow {
        name: "inline-pair",
        content: Some("a <S> b"),
        expected: "a <agents> b",
    },
];

/// Proves "Managed block replacement".
///
/// Covers: rust-core/managed-block-replacement
#[test]
fn managed_block_replacement() {
    for row in REPLACE_ROWS {
        let actual = match row.content {
            None => managed_file("AGENTS", AGENTS_BLOCK),
            Some(content) => replace_managed_block(&expand(content, ""), AGENTS_BLOCK),
        };
        assert_eq!(actual, expand(row.expected, ""), "row {}", row.name);
    }
}

/// One row of "Gitattributes block".
struct GitattributesRow {
    /// The row's content.
    content: &'static str,
    /// The expected text, or none when nothing is written.
    expected: Option<&'static str>,
}

/// The rows of "Gitattributes block", in table order.
const GITATTRIBUTES_ROWS: &[GitattributesRow] = &[
    GitattributesRow {
        content: "",
        expected: Some("<G>\n"),
    },
    GitattributesRow {
        content: "*.png binary\n",
        expected: Some("<G>\n\n*.png binary\n"),
    },
    GitattributesRow {
        content: "<G>\n*.png binary\n",
        expected: None,
    },
    GitattributesRow {
        content: "a\n<GS>\nold\n<GE>\nb\n",
        expected: Some("a\n<G>\nb\n"),
    },
    GitattributesRow {
        content: "<GE>\nx\n<GS>\n",
        expected: Some("<G>\n\n<GE>\nx\n<GS>\n"),
    },
];

/// Proves "Gitattributes block".
///
/// Covers: rust-core/gitattributes-block
#[test]
fn gitattributes_block() {
    for row in GITATTRIBUTES_ROWS {
        let content = expand(row.content, "");
        let actual = apply_gitattributes_block(&content);
        let expected = row.expected.map(|text| expand(text, ""));
        assert_eq!(actual, expected, "content {:?}", row.content);
    }
}

/// One row of "Project rules block".
struct RulesRow {
    /// The row's content.
    content: &'static str,
    /// The row's block, or none to remove it.
    block: Option<&'static str>,
    /// The expected text.
    expected: &'static str,
}

/// The rows of "Project rules block", in table order.
const RULES_ROWS: &[RulesRow] = &[
    RulesRow {
        content: "",
        block: Some("<rules>"),
        expected: "<rules>\n",
    },
    RulesRow {
        content: "x",
        block: Some("<rules>"),
        expected: "x\n\n<rules>\n",
    },
    RulesRow {
        content: "x\n",
        block: Some("<rules>"),
        expected: "x\n\n<rules>\n",
    },
    RulesRow {
        content: "# A\n\n<S>\nm\n<E>\n",
        block: Some("<rules>"),
        expected: "# A\n\n<rules>\n\n<S>\nm\n<E>\n",
    },
    RulesRow {
        content: "# A\n\n<RS>\nold\n<RE>\n\n<S>\nm\n<E>\n",
        block: Some("<rules>"),
        expected: "# A\n\n<rules>\n\n<S>\nm\n<E>\n",
    },
    RulesRow {
        content: "<rules>\nkeep",
        block: Some("<rules>"),
        expected: "<rules>\nkeep",
    },
    RulesRow {
        content: "# A\n\n<RS>\nold\n<RE>\n\n<S>\nm\n<E>\n",
        block: None,
        expected: "# A\n\n<S>\nm\n<E>\n",
    },
    RulesRow {
        content: "a\n<RS>\nold\n<RE>\nb",
        block: None,
        expected: "a\nb",
    },
    RulesRow {
        content: "plain\n",
        block: None,
        expected: "plain\n",
    },
];

/// Proves "Project rules block".
///
/// Covers: rust-core/project-rules-block
#[test]
fn project_rules_block() {
    for row in RULES_ROWS {
        let block = row.block.map(|text| expand(text, ""));
        let content = expand(row.content, "");
        let actual = apply_rules_block(&content, block.as_deref());
        assert_eq!(
            actual,
            expand(row.expected, ""),
            "content {:?}",
            row.content
        );
    }
}

/// One row of "Traceability block texts".
struct TraceTextRow {
    /// The file the block is for.
    file: TraceabilityFile,
    /// The expected text.
    expected: &'static str,
}

/// The rows of "Traceability block texts", in table order.
const TRACE_TEXT_ROWS: &[TraceTextRow] = &[
    TraceTextRow {
        file: TraceabilityFile::Planner,
        expected: PLANNER_TRACE,
    },
    TraceTextRow {
        file: TraceabilityFile::Agents,
        expected: AGENTS_TRACE,
    },
];

/// Proves "Traceability block texts".
///
/// Covers: rust-core/traceability-block-texts
#[test]
fn traceability_block_texts() {
    for row in TRACE_TEXT_ROWS {
        assert_eq!(
            traceability_block(row.file, "alpha, beta"),
            row.expected,
            "file {:?}",
            row.file
        );
    }
}

/// One row of "Traceability block placement".
struct PlacementRow {
    /// The row's content.
    content: &'static str,
    /// Whether the row applies a block.
    has_block: bool,
    /// The expected text.
    expected: &'static str,
}

/// The rows of "Traceability block placement", in table order.
const PLACEMENT_ROWS: &[PlacementRow] = &[
    PlacementRow {
        content: "x",
        has_block: true,
        expected: "x\n<trace>\n",
    },
    PlacementRow {
        content: "# A\n\n<S>\nm\n<E>\nrest\n",
        has_block: true,
        expected: "# A\n\n<S>\nm\n<E>\n<trace>\nrest\n",
    },
    PlacementRow {
        content: "# A\n<E>rest",
        has_block: true,
        expected: "# A\n<E>\n<trace>\nrest",
    },
    PlacementRow {
        content: "<!-- OSQ:TRACEABILITY:START -->\nold\n<!-- OSQ:TRACEABILITY:END -->\nz",
        has_block: true,
        expected: "z\n<trace>\n",
    },
    PlacementRow {
        content: "a\n<!-- OSQ:TRACEABILITY:START -->\nold\n<!-- OSQ:TRACEABILITY:END -->\nz",
        has_block: false,
        expected: "a\nz",
    },
    PlacementRow {
        content: "plain\n",
        has_block: false,
        expected: "plain\n",
    },
    PlacementRow {
        content: "",
        has_block: true,
        expected: "<trace>\n",
    },
];

/// Proves "Traceability block placement".
///
/// Covers: rust-core/traceability-block-placement
#[test]
fn traceability_block_placement() {
    let trace = traceability_block(TraceabilityFile::Planner, "alpha");
    for row in PLACEMENT_ROWS {
        let block = row.has_block.then(|| trace.clone());
        let content = expand(row.content, &trace);
        let actual = apply_traceability_block(&content, block.as_deref());
        assert_eq!(
            actual,
            expand(row.expected, &trace),
            "content {:?}",
            row.content
        );
    }
}
