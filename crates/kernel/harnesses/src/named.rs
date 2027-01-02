//! Building the adapter of the harness a role's settings name.

use std::collections::BTreeMap;

use osq_kernel_config::{Config, Harness as Name};
use osq_kernel_runners::Harness;

use crate::{ClaudeHarness, OpencodeHarness, PiHarness};

/// Builds the adapter of `name`, or `None` for a harness osq cannot start.
///
/// Implements: rust-harnesses/named-harness
#[must_use]
pub fn named_harness(
    name: Name,
    config: &Config,
    env: &BTreeMap<String, String>,
) -> Option<Box<dyn Harness>> {
    match name {
        Name::Pi => Some(Box::new(PiHarness::from_config(config, env))),
        Name::Opencode => Some(Box::new(OpencodeHarness::from_config(config, env))),
        Name::Claude => Some(Box::new(ClaudeHarness::from_config(config))),
        Name::Agy | Name::Codex | Name::Mock => None,
    }
}
