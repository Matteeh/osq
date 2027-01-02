//! Linter adapter: lint gates over change folders, crates and the link graph.
//!
//! A kernel crate depends only on core and other kernel crates (ADR 022).

pub mod appends;
pub mod async_runtimes;
pub mod children;
pub mod crate_layers;
pub mod dependents;
pub mod gates;
pub mod graph;
pub mod scan;
pub mod server_layers;
pub mod skips;
pub mod state_names;
pub mod tags;
pub mod workspace;

pub use appends::{AppendCall, append_calls};
pub use async_runtimes::{AsyncDependency, workspace_async_runtimes};
pub use children::{UnboundedChild, unbounded_children, workspace_unbounded_children};
pub use crate_layers::{CrateFinding, CrateLayer, CrateProblem, workspace_crate_layers};
pub use dependents::{MemberUses, part_uses, workspace_direct_dependents, workspace_member_uses};
pub use gates::{
    CompleteCapabilities, LiveReferences, OwnedOnce, ScopedCapability, TaggedFunctions,
    change_link_gates, link_gates,
};
pub use graph::{GraphError, build_link_graph};
pub use scan::{NodeSpawn, ScanError, node_spawns};
pub use server_layers::{ForeignName, server_layer_names};
pub use skips::{MutantSkip, mutant_skips};
pub use state_names::{
    ACCEPTED_STATE_NAMES, StateName, StateNameGrowth, state_name_growth, state_names,
};
pub use tags::{CodeItem, CodeTags, Tag, TagKind, code_tags};
pub use workspace::{
    workspace_append_calls, workspace_mutant_skips, workspace_node_spawns, workspace_server_layers,
    workspace_state_names,
};
