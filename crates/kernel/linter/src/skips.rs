//! Scanning Rust source text for cargo-mutants skips and their reasons.

use crate::scan::ScanError;
use std::path::PathBuf;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Attribute, Meta, Path, Token};

/// The comment prefix that gives a skip its reason.
const REASON_PREFIX: &str = "equivalent mutant:";

/// One attribute that tells cargo-mutants to skip an item.
///
/// Implements: rust-linter/mutant-skips
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutantSkip {
    /// The file the source came from, as the caller gave it.
    pub file: String,
    /// The 1-based line of the attribute's `#`.
    pub line: usize,
    /// The equivalent-mutant reason written above the attribute, if any.
    pub reason: Option<String>,
}

/// Returns every mutant skip in `source`, in source order.
///
/// # Errors
///
/// Returns `ScanError::Parse` when `source` does not parse.
///
/// Implements: rust-linter/mutant-skips
pub fn mutant_skips(file: &str, source: &str) -> Result<Vec<MutantSkip>, ScanError> {
    let syntax = syn::parse_file(source).map_err(|error| ScanError::Parse {
        path: PathBuf::from(file),
        line: error.span().start().line,
        message: error.to_string(),
    })?;
    let lines: Vec<&str> = source.lines().collect();
    let mut visitor = SkipVisitor {
        file,
        lines: &lines,
        skips: Vec::new(),
    };
    visitor.visit_file(&syntax);
    Ok(visitor.skips)
}

/// Collects the mutant skips it visits.
struct SkipVisitor<'source> {
    /// The file name to report on each skip.
    file: &'source str,
    /// The source's lines, for reading reasons the syntax tree drops.
    lines: &'source [&'source str],
    /// The skips found so far, in visit order.
    skips: Vec<MutantSkip>,
}

impl<'ast> Visit<'ast> for SkipVisitor<'_> {
    /// Records a skip attribute with its reason, then visits its children.
    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        if is_skip(attribute) {
            let line = attribute.pound_token.span.start().line;
            self.skips.push(MutantSkip {
                file: self.file.to_owned(),
                line,
                reason: reason_above(self.lines, line),
            });
        }
        syn::visit::visit_attribute(self, attribute);
    }
}

/// Whether an attribute tells cargo-mutants to skip an item.
fn is_skip(attribute: &Attribute) -> bool {
    if is_mutants_skip(attribute.path()) {
        return true;
    }
    if !attribute.path().is_ident("cfg_attr") {
        return false;
    }
    let Meta::List(list) = &attribute.meta else {
        return false;
    };
    Punctuated::<Meta, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .is_ok_and(|args| args.iter().any(holds_mutants_skip))
}

/// Whether one meta item is the path `mutants::skip`.
fn holds_mutants_skip(meta: &Meta) -> bool {
    matches!(meta, Meta::Path(path) if is_mutants_skip(path))
}

/// Whether a path is exactly the segments `mutants` and `skip`.
fn is_mutants_skip(path: &Path) -> bool {
    let mut segments = path.segments.iter();
    let Some(mutants) = segments.next() else {
        return false;
    };
    let Some(skip) = segments.next() else {
        return false;
    };
    mutants.ident == "mutants" && skip.ident == "skip" && segments.next().is_none()
}

/// Reads the equivalent-mutant reason from the lines directly above `line`.
fn reason_above(lines: &[&str], line: usize) -> Option<String> {
    let above = lines.get(..line.checked_sub(1)?)?;
    for line in above.iter().rev() {
        let text = line.trim_start();
        if let Some(reason) = reason_in_comment(text) {
            return (!reason.is_empty()).then(|| reason.to_owned());
        }
        if !text.starts_with("//") && !text.starts_with("#[") {
            return None;
        }
    }
    None
}

/// Returns a comment line's text after `equivalent mutant:`, if it holds one.
fn reason_in_comment(text: &str) -> Option<&str> {
    let comment = text.strip_prefix("//")?;
    let comment = comment.trim_start_matches('/').trim_start();
    Some(comment.strip_prefix(REASON_PREFIX)?.trim())
}
