//! The dashboard's built files, embedded in release builds and read from disk
//! otherwise (ADR 034 section 10).

use std::collections::BTreeMap;

use rust_embed::RustEmbed;

/// The files under `ui/dist`, as `rust-embed` lists them.
#[derive(RustEmbed)]
#[folder = "../../../ui/dist"]
#[cfg_attr(debug_assertions, allow_missing = true)]
struct DashboardFiles;

/// The built dashboard's files by their path below its folder.
///
/// Implements: rust-server/dashboard-files
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dashboard {
    /// Each file's bytes keyed by its path below `ui/dist`.
    files: BTreeMap<String, Vec<u8>>,
}

impl Dashboard {
    /// Builds a dashboard from the files it is given, keyed by their path.
    ///
    /// Implements: rust-server/dashboard-files
    #[must_use]
    pub fn of<I, P, B>(files: I) -> Self
    where
        I: IntoIterator<Item = (P, B)>,
        P: Into<String>,
        B: AsRef<[u8]>,
    {
        Self {
            files: files
                .into_iter()
                .map(|(path, body)| (path.into(), body.as_ref().to_vec()))
                .collect(),
        }
    }

    /// Reads the files of this repository's `ui/dist`, embedded in release
    /// builds and read from disk in any other build.
    ///
    /// Implements: rust-server/dashboard-files
    // equivalent mutant: cargo-mutants copies no file that git ignores, so `ui/dist` is missing there and this returns an empty dashboard either way.
    #[cfg_attr(docsrs, mutants::skip)]
    #[must_use]
    pub fn built() -> Self {
        let files = DashboardFiles::iter().filter_map(|path| {
            let file = DashboardFiles::get(&path)?;
            Some((path.into_owned(), file.data.into_owned()))
        });
        Self::of(files)
    }

    /// Returns one file's bytes by its exact path below the dashboard.
    pub(crate) fn file(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }
}
