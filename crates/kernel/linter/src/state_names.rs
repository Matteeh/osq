//! Scanning Rust source text for string literals that name osq's state.

use crate::scan::ScanError;
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;
use syn::Lit;

/// One string literal in a Rust source that names osq's state.
///
/// Implements: rust-linter/state-names
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateName {
    /// The file the source came from, as the caller gave it.
    pub file: String,
    /// The 1-based line the literal starts on.
    pub line: usize,
}

/// The words whose presence as a word in a string literal names osq's state.
const STATE_WORDS: &[&str] = &[
    ".run",
    ".jsonl",
    "change.jsonl",
    "plan.jsonl",
    "planner.jsonl",
    "validator.jsonl",
    "archive-specs.json",
    "archive-tried",
    "autopilot-stop.md",
    "delivery.lock",
    "paused.md",
    "plan-run.json",
    "stacked-on",
];

/// Returns every string literal in `source` that names osq's state, in source order.
///
/// # Errors
///
/// Returns `ScanError::Parse` when `source` is not Rust tokens.
///
/// Implements: rust-linter/state-names
pub fn state_names(file: &str, source: &str) -> Result<Vec<StateName>, ScanError> {
    let tokens = TokenStream::from_str(source).map_err(|error| ScanError::Parse {
        path: PathBuf::from(file),
        line: error.span().start().line,
        message: error.to_string(),
    })?;
    let mut names = Vec::new();
    collect_names(file, tokens, &mut names);
    Ok(names)
}

/// Walks a token stream at any depth, skipping attributes and recording state names.
fn collect_names(file: &str, stream: TokenStream, names: &mut Vec<StateName>) {
    let mut trees = stream.into_iter().peekable();
    while let Some(tree) = trees.next() {
        match tree {
            TokenTree::Punct(punct) if punct.as_char() == '#' => skip_attribute(&mut trees),
            TokenTree::Group(group) => collect_names(file, group.stream(), names),
            TokenTree::Literal(literal) => {
                if let Lit::Str(text) = Lit::new(literal.clone())
                    && names_state(&text.value())
                {
                    names.push(StateName {
                        file: file.to_owned(),
                        line: literal.span().start().line,
                    });
                }
            }
            _ => {}
        }
    }
}

/// Consumes an attribute's optional `!` and its bracket group, after `#`.
fn skip_attribute<I>(trees: &mut std::iter::Peekable<I>)
where
    I: Iterator<Item = TokenTree>,
{
    if matches!(trees.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '!') {
        let _ = trees.next();
    }
    if matches!(
        trees.peek(),
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket
    ) {
        let _ = trees.next();
    }
}

/// Whether a string's words include one that names osq's state.
fn names_state(value: &str) -> bool {
    value
        .split(|character: char| !is_word_char(character))
        .any(|word| STATE_WORDS.contains(&word))
}

/// Whether a character can be part of a word.
fn is_word_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
}

/// A crate whose files name osq's state more than its accepted number allows.
///
/// Implements: rust-linter/state-name-growth
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateNameGrowth {
    /// The crate's path, the part of the files' paths before `/src/`.
    pub member: String,
    /// The distinct files that name osq's state, in byte order.
    pub files: Vec<String>,
    /// The most files the crate may name osq's state in.
    pub accepted: usize,
}

impl fmt::Display for StateNameGrowth {
    /// Writes the crate, its count, its accepted number and its files on one line.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}: {} files name osq's state and {} may; reach it through osq-kernel-storage: {}",
            self.member,
            self.files.len(),
            self.accepted,
            self.files.join(", ")
        )
    }
}

/// Returns one finding per crate that names osq's state in more files than accepted.
///
/// Implements: rust-linter/state-name-growth
#[must_use]
pub fn state_name_growth(names: &[StateName], accepted: &[(&str, usize)]) -> Vec<StateNameGrowth> {
    let mut by_member: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for name in names {
        let Some((member, _)) = name.file.split_once("/src/") else {
            continue;
        };
        by_member
            .entry(member.to_owned())
            .or_default()
            .insert(name.file.clone());
    }
    let mut growth = Vec::new();
    for (member, files) in by_member {
        let allowed = accepted
            .iter()
            .find(|(name, _)| *name == member)
            .map_or(0, |(_, count)| *count);
        if files.len() > allowed {
            growth.push(StateNameGrowth {
                member,
                files: files.into_iter().collect(),
                accepted: allowed,
            });
        }
    }
    growth
}

/// The most files each crate of this repository may name osq's state in.
///
/// A number only ever goes down, or a crate leaves the list, as code moves
/// behind `osq-kernel-storage`. The linter kernel's 1 is `state_names.rs`.
pub const ACCEPTED_STATE_NAMES: &[(&str, usize)] = &[
    ("crates/core", 1),
    ("crates/features/approve", 17),
    ("crates/features/archive", 7),
    ("crates/features/capability", 1),
    ("crates/features/inbox", 1),
    ("crates/features/land", 4),
    ("crates/features/plan", 8),
    ("crates/features/retry", 16),
    ("crates/features/run", 28),
    ("crates/features/show", 9),
    ("crates/kernel/harnesses", 1),
    ("crates/kernel/linter", 1),
    ("crates/kernel/loop", 8),
    ("crates/kernel/sync", 7),
    ("crates/kernel/vcs", 1),
];
