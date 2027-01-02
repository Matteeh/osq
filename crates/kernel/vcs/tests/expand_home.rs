//! Proves which paths start in the home folder.

use std::path::{Path, PathBuf};

use osq_kernel_vcs::expand_home;

/// Proves only `~` alone and a leading `~/` are the home folder.
///
/// Covers: rust-vcs/expanded-paths
#[test]
fn expanded_paths() {
    let rows = [
        ("~", "/home/me"),
        ("~/kept", "/home/me/kept"),
        ("~other/kept", "~other/kept"),
        ("/kept", "/kept"),
    ];
    for (path, expected) in rows {
        assert_eq!(
            expand_home(path, Path::new("/home/me")),
            PathBuf::from(expected),
            "{path}"
        );
    }
}
