//! Proves the language presets and the language that owns a path.

use osq_core::{Language, language_of};

/// Covers: rust-core/language-presets
#[test]
fn language_presets() {
    assert_eq!(
        Language::ALL,
        [
            Language::TypeScript,
            Language::Rust,
            Language::Python,
            Language::Go,
        ]
    );
    let rows = [
        (
            Language::TypeScript,
            "typescript",
            "TypeScript/JavaScript",
            &["package.json"][..],
            &["package-lock.json", "pnpm-lock.yaml", "yarn.lock"][..],
            &[".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"][..],
        ),
        (
            Language::Rust,
            "rust",
            "Rust",
            &["Cargo.toml"][..],
            &["Cargo.lock"][..],
            &[".rs"][..],
        ),
        (
            Language::Python,
            "python",
            "Python",
            &["pyproject.toml"][..],
            &["poetry.lock", "uv.lock"][..],
            &[".py"][..],
        ),
        (
            Language::Go,
            "go",
            "Go",
            &["go.mod"][..],
            &["go.sum"][..],
            &[".go"][..],
        ),
    ];
    for (language, id, name, manifests, lock_files, extensions) in rows {
        assert_eq!(language.id(), id);
        assert_eq!(language.name(), name);
        assert_eq!(language.manifests(), manifests);
        assert_eq!(language.lock_files(), lock_files);
        assert_eq!(language.extensions(), extensions);
    }
}

/// Covers: rust-core/paths-and-their-languages
#[test]
fn paths_and_their_languages() {
    let manifests = vec![
        "package.json".to_owned(),
        "crates/core/Cargo.toml".to_owned(),
    ];
    let rows = [
        ("src/index.ts", Some(Language::TypeScript)),
        ("pnpm-lock.yaml", Some(Language::TypeScript)),
        ("package.json", Some(Language::TypeScript)),
        ("crates/core/src/lib.rs", Some(Language::Rust)),
        ("crates/core/Cargo.lock", Some(Language::Rust)),
        ("crates/core/Cargo.toml", Some(Language::Rust)),
        ("crates/core/notes.md", None),
        ("crates/core/build.ts", None),
        ("crates/core/tests/fixtures/golden.ts", None),
        ("tools/x.rs", None),
        ("top.txt", None),
    ];
    for (path, expected) in rows {
        assert_eq!(language_of(path, &manifests), expected, "path {path}");
    }
}

/// Covers: rust-core/no-manifest
#[test]
fn no_manifest() {
    assert_eq!(language_of("src/main.rs", &[]), None);
    assert_eq!(language_of("notes.txt", &[]), None);
}

/// Covers: rust-core/two-packages-in-one-folder
#[test]
fn two_packages_in_one_folder() {
    let manifests = vec![
        "tools/package.json".to_owned(),
        "tools/Cargo.toml".to_owned(),
    ];
    let rows = [
        ("tools/a.ts", Some(Language::TypeScript)),
        ("tools/src/b.rs", Some(Language::Rust)),
        ("tools/c.py", None),
        ("tools/.rs", None),
    ];
    for (path, expected) in rows {
        assert_eq!(language_of(path, &manifests), expected, "path {path}");
    }
}
