//! Scanning a server file for names that its layer may not use.

use crate::scan::ScanError;
use proc_macro2::{TokenStream, TokenTree};
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

/// The folder whose files the server layer gate reads.
const SERVER_SRC: &str = "crates/apps/server/src/";
/// The layers that may not name a kernel crate.
const KERNEL_FREE_LAYERS: &[&str] = &["http", "mcp"];
/// The identifier prefix that `http` and `mcp` may not name.
const KERNEL_PREFIX: &str = "osq_kernel_";
/// The layer that may not name a transport crate.
const DISPATCH_LAYER: &str = "dispatch";
/// The transport crate names that `dispatch` may not name.
const TRANSPORTS: &[&str] = &["axum", "hyper", "rmcp", "tokio", "tower"];

/// One name in a server file that its layer may not use.
///
/// Implements: rust-linter/server-layer-names
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignName {
    /// The file the source came from, as the caller gave it.
    pub file: String,
    /// The 1-based line the name appears on.
    pub line: usize,
    /// The name the layer may not use.
    pub name: String,
}

impl fmt::Display for ForeignName {
    /// Writes the name as rust-linter "Server layer names" words it.
    ///
    /// Implements: rust-linter/server-layer-names
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{} names {}", self.file, self.line, self.name)
    }
}

/// The names one server layer refuses.
#[derive(Clone, Copy)]
enum Rule {
    /// Every identifier that starts with `osq_kernel_`.
    KernelPrefix,
    /// The transport crate identifiers `axum`, `hyper`, `rmcp`, `tokio` and `tower`.
    Transports,
}

/// Returns every name in `source` that the file's server layer may not use, in source order.
///
/// # Errors
///
/// Returns `ScanError::Parse` when a scanned file's source is not Rust tokens.
///
/// Implements: rust-linter/server-layer-names
pub fn server_layer_names(file: &str, source: &str) -> Result<Vec<ForeignName>, ScanError> {
    let Some(rule) = rule_of(file) else {
        return Ok(Vec::new());
    };
    let tokens = TokenStream::from_str(source).map_err(|error| ScanError::Parse {
        path: PathBuf::from(file),
        line: error.span().start().line,
        message: error.to_string(),
    })?;
    let mut names = Vec::new();
    collect_names(file, tokens, rule, &mut names);
    Ok(names)
}

/// Returns the rule a server file's layer follows, or `None` when it has no restriction.
fn rule_of(file: &str) -> Option<Rule> {
    let layer = layer_of(file)?;
    if KERNEL_FREE_LAYERS.contains(&layer) {
        Some(Rule::KernelPrefix)
    } else if layer == DISPATCH_LAYER {
        Some(Rule::Transports)
    } else {
        None
    }
}

/// Returns the first path part after the server's `src/` folder, without its `.rs`.
fn layer_of(file: &str) -> Option<&str> {
    let relative = file.strip_prefix(SERVER_SRC)?;
    let segment = relative.split('/').next()?;
    Some(segment.strip_suffix(".rs").unwrap_or(segment))
}

/// Walks a token stream at any depth, recording forbidden identifiers.
fn collect_names(file: &str, stream: TokenStream, rule: Rule, names: &mut Vec<ForeignName>) {
    for tree in stream {
        match tree {
            TokenTree::Group(group) => collect_names(file, group.stream(), rule, names),
            TokenTree::Ident(ident) => {
                let name = ident.to_string();
                if forbids(rule, &name) {
                    names.push(ForeignName {
                        file: file.to_owned(),
                        line: ident.span().start().line,
                        name,
                    });
                }
            }
            _ => {}
        }
    }
}

/// Whether a rule refuses an identifier.
fn forbids(rule: Rule, name: &str) -> bool {
    match rule {
        Rule::KernelPrefix => name.starts_with(KERNEL_PREFIX),
        Rule::Transports => TRANSPORTS.contains(&name),
    }
}
