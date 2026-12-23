//! Languages osq knows and the language that owns a path (ADR 017).
//!
//! The presets are TypeScript's `LANGUAGE_PRESETS` as data, and
//! [`language_of`] reads no file: the caller gives the manifests it found.
//!
//! Implements: rust-core/languages
//! Implements: rust-core/language-of-a-path

/// A language osq knows, in preset order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Language {
    /// TypeScript and JavaScript.
    TypeScript,
    /// Rust.
    Rust,
    /// Python.
    Python,
    /// Go.
    Go,
}

impl Language {
    /// Every language, in preset order.
    pub const ALL: [Self; 4] = [Self::TypeScript, Self::Rust, Self::Python, Self::Go];

    /// The language's config id.
    ///
    /// Implements: rust-core/languages
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::TypeScript => "typescript",
            Self::Rust => "rust",
            Self::Python => "python",
            Self::Go => "go",
        }
    }

    /// The language's display name.
    ///
    /// Implements: rust-core/languages
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::TypeScript => "TypeScript/JavaScript",
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::Go => "Go",
        }
    }

    /// The manifest file names that mark a folder as this language's package.
    ///
    /// Implements: rust-core/languages
    #[must_use]
    pub const fn manifests(self) -> &'static [&'static str] {
        match self {
            Self::TypeScript => &["package.json"],
            Self::Rust => &["Cargo.toml"],
            Self::Python => &["pyproject.toml"],
            Self::Go => &["go.mod"],
        }
    }

    /// The lock file names this language owns.
    ///
    /// Implements: rust-core/languages
    #[must_use]
    pub const fn lock_files(self) -> &'static [&'static str] {
        match self {
            Self::TypeScript => &["package-lock.json", "pnpm-lock.yaml", "yarn.lock"],
            Self::Rust => &["Cargo.lock"],
            Self::Python => &["poetry.lock", "uv.lock"],
            Self::Go => &["go.sum"],
        }
    }

    /// The file extensions this language owns.
    ///
    /// Implements: rust-core/languages
    #[must_use]
    pub const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::TypeScript => &[".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"],
            Self::Rust => &[".rs"],
            Self::Python => &[".py"],
            Self::Go => &[".go"],
        }
    }
}

/// The folder part of a POSIX path, empty for a root file.
fn folder_of(file_path: &str) -> &str {
    file_path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// The file part of a POSIX path.
fn base_name_of(file_path: &str) -> &str {
    file_path
        .rsplit_once('/')
        .map_or(file_path, |(_, base)| base)
}

/// The extension of a POSIX path, empty when it has none.
fn extension_of(file_path: &str) -> &str {
    let base = base_name_of(file_path);
    match base.rfind('.') {
        Some(dot) if dot > 0 => &base[dot..],
        _ => "",
    }
}

/// Whether a package of `language` claims a path with this base name and
/// extension.
fn claims(language: Language, base: &str, extension: &str) -> bool {
    language.extensions().contains(&extension)
        || language.manifests().contains(&base)
        || language.lock_files().contains(&base)
}

/// The language of a project-relative POSIX path, given the manifests that
/// exist.
///
/// It reads no file. The nearest folder at or above the path's folder that
/// holds a package decides: the first language in preset order whose package
/// there claims the path by extension, manifest or lock file, or none when no
/// package there claims it. It never looks further up.
///
/// Implements: rust-core/language-of-a-path
#[must_use]
pub fn language_of(path: &str, manifests: &[String]) -> Option<Language> {
    let base = base_name_of(path);
    let extension = extension_of(path);
    let mut folder = folder_of(path);
    let mut ancestors = vec![folder];
    while let Some((parent, _)) = folder.rsplit_once('/') {
        folder = parent;
        ancestors.push(folder);
    }
    if !folder.is_empty() {
        ancestors.push("");
    }
    for folder in ancestors {
        let mut has_package = false;
        for language in Language::ALL {
            let holds = manifests.iter().any(|manifest| {
                folder_of(manifest) == folder
                    && language.manifests().contains(&base_name_of(manifest))
            });
            if !holds {
                continue;
            }
            has_package = true;
            if claims(language, base, extension) {
                return Some(language);
            }
        }
        if has_package {
            return None;
        }
    }
    None
}
