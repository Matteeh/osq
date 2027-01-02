//! The copy of this repository's history that the corpus tests read.

use std::path::PathBuf;
use std::process::Command;

/// A copy of this repository's history at one commit, from
/// `scripts/archive-corpus.sh`.
pub fn corpus_root() -> PathBuf {
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../scripts/archive-corpus.sh"
    );
    let run = Command::new("sh")
        .args([script, env!("CARGO_TARGET_TMPDIR")])
        .output()
        .expect("run the corpus script");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    PathBuf::from(String::from_utf8_lossy(&run.stdout).trim_end())
}
