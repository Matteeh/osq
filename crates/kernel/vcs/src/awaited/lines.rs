//! Parsing one `.run/stacked-on` overlap line.

/// One parsed overlap line of a `.run/stacked-on` file.
pub(super) struct OverlapLine<'a> {
    /// The awaited change folder.
    pub(super) folder: &'a str,
    /// The hash the line recorded.
    pub(super) hash: &'a str,
    /// The capabilities the line names, empty parts left out.
    pub(super) capabilities: Vec<String>,
}

/// Parses `line` when it holds a folder, a hash, the word `overlap` and a
/// fourth word of comma-separated capabilities.
///
/// Implements: rust-vcs/awaited-changes
pub(super) fn parse_overlap(line: &str) -> Option<OverlapLine<'_>> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 4 || fields[2] != "overlap" {
        return None;
    }
    Some(OverlapLine {
        folder: fields[0],
        hash: fields[1],
        capabilities: fields[3]
            .split(',')
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect(),
    })
}
