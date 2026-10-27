//! Land modes: whether a change lands by itself or after a human tries it.
//!
//! Core names the modes and their texts; it never reads a proposal or config.
//!
//! Implements: rust-core/land-modes

/// Whether a change lands by itself or after a human tries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandMode {
    /// The change lands once its checks pass.
    Auto,
    /// A human tries the change before it lands.
    Manual,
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
