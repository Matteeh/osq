//! The tests a verify command names, and whether they already stand.

use super::{Input, join_folder, named, regular_file};

/// The tests `verify` names, in command order with named paths first, or none
/// when the command names no test or names something still to be made.
///
/// Implements: rust-lint/lint-red-verifies
pub(super) fn tests(input: &Input, verify: &str) -> Option<Vec<String>> {
    if !named::missing(input.root, verify).is_empty() {
        return None;
    }
    let mut tests = named_tests(input, verify);
    tests.extend(cargo_tests(input, verify)?);
    (!tests.is_empty()).then_some(tests)
}

/// The verify's named paths that are existing gated test files.
fn named_tests(input: &Input, verify: &str) -> Vec<String> {
    named::list(verify)
        .into_iter()
        .filter(|path| !path.starts_with("./"))
        .filter(|path| regular_file(input.root, path) && input.gated.covers(path))
        .collect()
}

/// The files a `cargo test` command's `--test` flags name, or none when one
/// of them finds no file.
fn cargo_tests(input: &Input, verify: &str) -> Option<Vec<String>> {
    let tokens = named::tokenize(verify);
    if tokens.first().map(String::as_str) != Some("cargo")
        || tokens.get(1).map(String::as_str) != Some("test")
    {
        return Some(Vec::new());
    }
    let packages = package_filters(&tokens);
    let mut tests = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token != "--test" {
            continue;
        }
        let name = tokens.get(index + 1)?;
        tests.push(find_test(input, &packages, name)?);
    }
    Some(tests)
}

/// The package names a verify names with `-p` or `--package`.
fn package_filters(tokens: &[String]) -> Vec<String> {
    tokens
        .windows(2)
        .filter(|pair| pair[0] == "-p" || pair[0] == "--package")
        .map(|pair| pair[1].clone())
        .collect()
}

/// The first crate folder holding `tests/<name>.rs` in the allowed packages.
fn find_test(input: &Input, packages: &[String], name: &str) -> Option<String> {
    let relative = format!("tests/{name}.rs");
    input
        .gated
        .crates()
        .iter()
        .filter(|entry| {
            packages.is_empty()
                || entry
                    .package
                    .as_ref()
                    .is_some_and(|package| packages.contains(package))
        })
        .map(|entry| join_folder(&entry.folder, &relative))
        .find(|path| regular_file(input.root, path))
}
