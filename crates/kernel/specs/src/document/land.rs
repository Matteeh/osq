//! Reading a proposal's `land` and `try` frontmatter keys.

use super::frontmatter::parse_frontmatter;
use super::yaml::lookup;
use crate::markdown::text::js_trim;
use osq_core::LandMode;
use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

/// A proposal's land key: absent, a mode, or a value that is not one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LandField {
    /// The key is missing, or the frontmatter does not parse.
    Absent,
    /// The key holds a land mode.
    Mode(LandMode),
    /// The key holds any other value.
    Invalid,
}

/// A proposal's `land` and `try` frontmatter keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalLand {
    /// The proposal's land key.
    pub land: LandField,
    /// The trimmed, non-empty `try` string, or none.
    pub try_text: Option<String>,
}

/// Reads a proposal's `land` and `try` keys, never failing.
///
/// A proposal without parseable frontmatter gives `LandField::Absent` and no
/// `try_text`.
///
/// Implements: rust-specs/proposal-land
#[must_use]
pub fn read_proposal_land(text: &str) -> ProposalLand {
    let Ok(frontmatter) = parse_frontmatter(text) else {
        return ProposalLand {
            land: LandField::Absent,
            try_text: None,
        };
    };
    ProposalLand {
        land: land_field(&frontmatter.data),
        try_text: try_text(&frontmatter.data),
    }
}

/// The land field of a parsed frontmatter mapping.
fn land_field(data: &Hash) -> LandField {
    match lookup(data, "land") {
        None => LandField::Absent,
        Some(Yaml::String(text)) => match LandMode::parse(js_trim(text)) {
            Some(mode) => LandField::Mode(mode),
            None => LandField::Invalid,
        },
        Some(_) => LandField::Invalid,
    }
}

/// The trimmed, non-empty `try` string of a parsed frontmatter mapping.
fn try_text(data: &Hash) -> Option<String> {
    match lookup(data, "try") {
        Some(Yaml::String(text)) if !js_trim(text).is_empty() => Some(js_trim(text).to_string()),
        _ => None,
    }
}
