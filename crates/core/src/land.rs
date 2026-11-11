//! Land modes: whether a change lands by itself or after a human tries it.
//!
//! Core names the modes and their texts; it never reads a proposal or config.
//! [`land_next`] picks which archived change lands next, with no IO.
//!
//! Implements: rust-core/land-modes
//! Implements: rust-core/land-schedule

/// Whether a change lands by itself or after a human tries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandMode {
    /// The change lands once its checks pass.
    Auto,
    /// A human tries the change before it lands.
    Manual,
}

/// One archived change the loop may land.
///
/// Implements: rust-core/land-schedule
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandCandidate {
    /// The change's id.
    pub id: String,
    /// Whether the change lands by itself or after a human tries it.
    pub mode: LandMode,
    /// Whether a stop is recorded for the change.
    pub stopped: bool,
    /// The changes it depends on that have not landed.
    pub waiting_on: Vec<String>,
    /// Whether a land was already tried on the commits it has now.
    pub tried: bool,
}

/// The id of the change to land next, or none.
///
/// It gives none while a change is landing, since changes land one at a time.
/// Otherwise it gives the first candidate, in the order given, whose mode is
/// auto, which is not stopped, waits on nothing and was not tried.
///
/// Implements: rust-core/land-schedule
#[must_use]
pub fn land_next(candidates: &[LandCandidate], landing: bool) -> Option<&str> {
    if landing {
        return None;
    }
    candidates
        .iter()
        .find(|candidate| {
            candidate.mode == LandMode::Auto
                && !candidate.stopped
                && candidate.waiting_on.is_empty()
                && !candidate.tried
        })
        .map(|candidate| candidate.id.as_str())
}

impl LandMode {
    /// The mode's text: `auto` or `manual`.
    ///
    /// Implements: rust-core/land-modes
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }

    /// The mode whose text equals `text`, or none for any other text.
    ///
    /// The text is matched exactly: case and whitespace are part of it.
    ///
    /// Implements: rust-core/land-modes
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Self::Auto),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}
