//! Scanning a workspace's members for broken crate layers and inherited lints.

use crate::async_runtimes::{
    LOCK, MANIFEST, member_package_name, parse_lock, strip_comment, value_after,
};
use crate::scan::ScanError;
use crate::workspace::{read_text, workspace_members};
use std::path::Path;
use std::{collections::BTreeMap, fmt};

/// The `[lints]` table header.
const LINTS_TABLE: &str = "[lints]";
/// The key in a `[lints]` table that inherits the workspace's lints.
const WORKSPACE_KEY: &str = "workspace";
/// The key before any table that inherits the workspace's lints.
const LINTS_WORKSPACE_KEY: &str = "lints.workspace";
/// The value that inherits the workspace's lints.
const INHERIT: &str = "true";
/// The server member's path, whose dependencies ADR 034 section 1 limits.
const SERVER_MEMBER: &str = "crates/apps/server";
/// The CLI member's path, which may depend on the server.
const CLI_MEMBER: &str = "crates/apps/cli";

/// One layer of ADR 022, ranked from lowest to highest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CrateLayer {
    /// The `crates/core` layer, which depends on nothing in the workspace.
    Core,
    /// The `crates/kernel` layer, which depends on core and kernel crates.
    Kernel,
    /// The `crates/features` layer, which depends on kernel and core crates.
    Feature,
    /// The `crates/apps` layer, which may depend on every layer below it.
    App,
}

impl CrateLayer {
    /// Reads a member path's layer, or `None` when it is under no layer folder.
    fn of(member: &str) -> Option<Self> {
        match member {
            "crates/core" => Some(Self::Core),
            _ if member.starts_with("crates/kernel/") => Some(Self::Kernel),
            _ if member.starts_with("crates/features/") => Some(Self::Feature),
            _ if member.starts_with("crates/apps/") => Some(Self::App),
            _ => None,
        }
    }
}

impl fmt::Display for CrateLayer {
    /// Writes the layer as its folder's name.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Core => "core",
            Self::Kernel => "kernel",
            Self::Feature => "feature",
            Self::App => "app",
        };
        formatter.write_str(name)
    }
}

/// What a member does that breaks ADR 022's layers or ADR 023's inherited lints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CrateProblem {
    /// The member sits under no layer folder.
    NoLayer {
        /// The member's path as the workspace manifest lists it.
        path: String,
    },
    /// The member depends on a member of its own or a higher layer.
    Dependency {
        /// The member's own layer.
        member_layer: CrateLayer,
        /// The package the member depends on.
        package: String,
        /// The depended-on package's layer.
        package_layer: CrateLayer,
    },
    /// The member's manifest does not inherit the workspace lints.
    Lints,
}

/// One member and the problem it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateFinding {
    /// The member's package name.
    pub member: String,
    /// The problem the member has.
    pub problem: CrateProblem,
}

impl fmt::Display for CrateFinding {
    /// Writes the finding as rust-linter "Crate layer gate" words its row.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.problem {
            CrateProblem::NoLayer { path } => {
                write!(
                    formatter,
                    "{}: {path} is under no layer folder",
                    self.member
                )
            }
            CrateProblem::Dependency {
                member_layer,
                package,
                package_layer,
            } => write!(
                formatter,
                "{} ({member_layer}) depends on {package} ({package_layer})",
                self.member
            ),
            CrateProblem::Lints => write!(
                formatter,
                "{}: Cargo.toml does not inherit the workspace lints",
                self.member
            ),
        }
    }
}

/// One workspace member read from its path and manifest.
struct Member {
    /// The member's path as the workspace manifest lists it.
    path: String,
    /// The member's package name.
    package: String,
    /// The member's layer, or `None` when it is under no layer folder.
    layer: Option<CrateLayer>,
    /// Whether the member's manifest inherits the workspace lints.
    inherits_lints: bool,
}

/// Returns every member of the workspace at `root` that breaks a layer or lint rule.
///
/// The findings are sorted by member name, and one member's come as its no-layer
/// finding, then its dependency findings by package name, then its lints finding.
///
/// # Errors
///
/// Returns `ScanError::Read` for a missing or unreadable manifest or lock, and
/// `ScanError::Manifest` for a member manifest without a package name.
///
/// Implements: rust-linter/crate-layer-gate
pub fn workspace_crate_layers(root: &Path) -> Result<Vec<CrateFinding>, ScanError> {
    let paths = workspace_members(root)?;
    let graph = parse_lock(&read_text(&root.join(LOCK))?);
    let members = paths
        .iter()
        .map(|path| read_member(root, path))
        .collect::<Result<Vec<_>, _>>()?;
    let mut findings = Vec::new();
    for member in &members {
        findings.extend(member_findings(member, &members, &graph));
    }
    findings.sort_by(|left, right| left.member.cmp(&right.member));
    Ok(findings)
}

/// Reads one member's path and manifest.
fn read_member(root: &Path, path: &str) -> Result<Member, ScanError> {
    let manifest_path = root.join(path).join(MANIFEST);
    let package = member_package_name(&manifest_path)?;
    let manifest = read_text(&manifest_path)?;
    Ok(Member {
        path: path.to_owned(),
        package,
        layer: CrateLayer::of(path),
        inherits_lints: inherits_lints(&manifest),
    })
}

/// Returns every finding one member has.
fn member_findings(
    member: &Member,
    members: &[Member],
    graph: &BTreeMap<String, Vec<String>>,
) -> Vec<CrateFinding> {
    let mut findings = Vec::new();
    match member.layer {
        None => findings.push(CrateFinding {
            member: member.package.clone(),
            problem: CrateProblem::NoLayer {
                path: member.path.clone(),
            },
        }),
        Some(layer) => findings.extend(dependency_findings(member, layer, members, graph)),
    }
    if !member.inherits_lints {
        findings.push(CrateFinding {
            member: member.package.clone(),
            problem: CrateProblem::Lints,
        });
    }
    findings
}

/// Returns every layer break in one member's dependencies, by package name.
fn dependency_findings(
    member: &Member,
    layer: CrateLayer,
    members: &[Member],
    graph: &BTreeMap<String, Vec<String>>,
) -> Vec<CrateFinding> {
    let mut packages: Vec<&String> = graph.get(&member.package).into_iter().flatten().collect();
    packages.sort();
    packages.dedup();
    packages
        .into_iter()
        .filter_map(|package| {
            let dependency = members
                .iter()
                .find(|candidate| candidate.package == *package)?;
            let package_layer = dependency.layer?;
            if breaks_layer(member, layer, dependency, package_layer) {
                Some(CrateFinding {
                    member: member.package.clone(),
                    problem: CrateProblem::Dependency {
                        member_layer: layer,
                        package: package.to_owned(),
                        package_layer,
                    },
                })
            } else {
                None
            }
        })
        .collect()
}

/// Whether a member may not depend on another member, given both their layers.
fn breaks_layer(
    member: &Member,
    layer: CrateLayer,
    dependency: &Member,
    package_layer: CrateLayer,
) -> bool {
    if member.path == SERVER_MEMBER {
        return package_layer >= CrateLayer::Feature;
    }
    if member.path == CLI_MEMBER && dependency.path == SERVER_MEMBER {
        return false;
    }
    package_layer >= layer && !(layer == CrateLayer::Kernel && package_layer == CrateLayer::Kernel)
}

/// Whether a member manifest inherits the workspace lints.
fn inherits_lints(manifest: &str) -> bool {
    let mut in_lints = false;
    let mut before_tables = true;
    for line in manifest.lines() {
        let code = strip_comment(line).trim();
        if code.starts_with('[') {
            before_tables = false;
            in_lints = code == LINTS_TABLE;
        } else if in_lints {
            if value_after(code, WORKSPACE_KEY) == Some(INHERIT) {
                return true;
            }
        } else if before_tables && value_after(code, LINTS_WORKSPACE_KEY) == Some(INHERIT) {
            return true;
        }
    }
    false
}
