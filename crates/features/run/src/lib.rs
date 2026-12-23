//! The run feature: hands one task at a time to an executor and verifies it.
//!
//! A feature crate depends only on kernel crates and core, never on another feature (ADR 022).

mod feature;
mod prompt;
mod tick;

pub use feature::RunFeature;
pub use prompt::{PriorAttempt, RestoredWork, executor_prompt, executor_prompt_restored};
pub use tick::tick_task_checkbox;
