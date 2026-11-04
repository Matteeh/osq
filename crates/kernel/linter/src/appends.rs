//! Scanning Rust source text for method calls that open a file to append.

use crate::scan::ScanError;
use std::path::PathBuf;
use syn::visit::Visit;
use syn::{Expr, ExprMethodCall, Lit};

/// One place a Rust source opens a file to append.
///
/// Implements: rust-linter/append-calls
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendCall {
    /// The file the source came from, as the caller gave it.
    pub file: String,
    /// The 1-based line of the method's name.
    pub line: usize,
}

/// Returns every call in `source` that opens a file to append, in source order.
///
/// # Errors
///
/// Returns `ScanError::Parse` when `source` does not parse.
///
/// Implements: rust-linter/append-calls
pub fn append_calls(file: &str, source: &str) -> Result<Vec<AppendCall>, ScanError> {
    let syntax = syn::parse_file(source).map_err(|error| ScanError::Parse {
        path: PathBuf::from(file),
        line: error.span().start().line,
        message: error.to_string(),
    })?;
    let mut visitor = AppendVisitor {
        file,
        calls: Vec::new(),
    };
    visitor.visit_file(&syntax);
    Ok(visitor.calls)
}

/// Collects the append calls it visits.
struct AppendVisitor<'source> {
    /// The file name to report on each call.
    file: &'source str,
    /// The calls found so far, in visit order.
    calls: Vec<AppendCall>,
}

impl<'ast> Visit<'ast> for AppendVisitor<'_> {
    /// Records a call that opens a file to append, then visits its children.
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if is_append(call) {
            self.calls.push(AppendCall {
                file: self.file.to_owned(),
                line: call.method.span().start().line,
            });
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

/// Whether a method call opens a file to append.
fn is_append(call: &ExprMethodCall) -> bool {
    if call.method != "append" || call.args.len() != 1 {
        return false;
    }
    let Some(Expr::Lit(literal)) = call.args.first() else {
        return false;
    };
    matches!(&literal.lit, Lit::Bool(value) if value.value)
}
