//! The typed settings `osq.toml` holds and the readers of its file.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::blocks::{
    self, AgyConfig, AutopilotConfig, BannedWord, ClaudeConfig, CodexConfig, FormatConfig, Gates,
    LandConfig, Limits, OpencodeConfig, PiConfig, Planning, RetryConfig, ServeConfig, StateConfig,
    Timeouts, TraceabilityConfig, VcsConfig, WatchConfig,
};
use crate::error::ConfigError;
use crate::roles::{ExecutorConfig, PlannerConfig, ValidatorConfig};
use osq_core::NoticeLimits;

mod checks;
mod harnesses;
mod lists;
mod roles;
mod run;
mod table;

/// TypeScript's default for `maxConcurrency`.
const DEFAULT_MAX_CONCURRENCY: u64 = 1;

/// The top-level keys `osq.toml` may hold.
const TOP_LEVEL_KEYS: &[&str] = &[
    "maxConcurrency",
    "timeouts",
    "vcs",
    "executor",
    "planner",
    "validator",
    "pi",
    "agy",
    "opencode",
    "codex",
    "claude",
    "limits",
    "gates",
    "planning",
    "bannedWords",
    "traceability",
    "land",
    "watch",
    "autopilot",
    "format",
    "retry",
    "serve",
    "notices",
    "state",
];

/// The settings `osq.toml` holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// How many tasks osq runs at once.
    pub max_concurrency: u64,
    /// Every timeout osq applies.
    pub timeouts: Timeouts,
    /// The version control settings.
    pub vcs: VcsConfig,
    /// The harness and model that execute a task.
    pub executor: ExecutorConfig,
    /// The harness, model and agent that plan a change.
    pub planner: PlannerConfig,
    /// Whether `osq.toml` holds a `[planner]` table, rather than the planner
    /// following the executor.
    pub planner_named: bool,
    /// The validator's settings, absent when osq runs no validator.
    pub validator: Option<ValidatorConfig>,
    /// The pi harness's settings.
    pub pi: PiConfig,
    /// The agy harness's settings.
    pub agy: AgyConfig,
    /// The opencode harness's settings.
    pub opencode: OpencodeConfig,
    /// The codex harness's settings.
    pub codex: CodexConfig,
    /// The claude harness's settings.
    pub claude: ClaudeConfig,
    /// Every lint limit osq applies.
    pub limits: Limits,
    /// The gates a run applies.
    pub gates: Gates,
    /// The plan report's measurement settings.
    pub planning: Planning,
    /// The words the project bans from its code.
    pub banned_words: Vec<BannedWord>,
    /// The scenario traceability settings.
    pub traceability: TraceabilityConfig,
    /// The land settings.
    pub land: LandConfig,
    /// The watch settings.
    pub watch: WatchConfig,
    /// The autopilot settings.
    pub autopilot: AutopilotConfig,
    /// Each language's format command.
    pub format: FormatConfig,
    /// The retry settings.
    pub retry: RetryConfig,
    /// The server settings.
    pub serve: ServeConfig,
    /// The notice settings.
    pub notices: NoticeLimits,
    /// The state settings.
    pub state: StateConfig,
}

impl Default for Config {
    fn default() -> Self {
        let executor = ExecutorConfig::default();
        Self {
            max_concurrency: DEFAULT_MAX_CONCURRENCY,
            timeouts: Timeouts::default(),
            vcs: VcsConfig::default(),
            planner: PlannerConfig::following(&executor),
            planner_named: false,
            executor,
            validator: None,
            pi: PiConfig::default(),
            agy: AgyConfig::default(),
            opencode: OpencodeConfig::default(),
            codex: CodexConfig::default(),
            claude: ClaudeConfig::default(),
            limits: Limits::default(),
            gates: Gates::default(),
            planning: Planning::default(),
            banned_words: Vec::new(),
            traceability: TraceabilityConfig::default(),
            land: LandConfig::default(),
            watch: WatchConfig::default(),
            autopilot: AutopilotConfig::default(),
            format: FormatConfig::default(),
            retry: RetryConfig::default(),
            serve: ServeConfig::default(),
            notices: NoticeLimits::default(),
            state: StateConfig::default(),
        }
    }
}

/// Reads `<root>/osq.toml` into a `Config`, giving the defaults when absent.
///
/// # Errors
///
/// Returns `ConfigError::Read` when the file exists but cannot be read as
/// UTF-8 text, and whatever `parse_config` returns for its text.
///
/// Implements: rust-config/config-file
pub fn load_config(root: &Path) -> Result<Config, ConfigError> {
    let path = root.join("osq.toml");
    match fs::read_to_string(&path) {
        Ok(text) => parse_config(&text),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Config::default()),
        Err(error) => Err(ConfigError::Read {
            path,
            message: error.to_string(),
        }),
    }
}

/// Turns `osq.toml` text into a `Config`, one table at a time.
///
/// # Errors
///
/// Returns `ConfigError::Syntax` when the text is not TOML, and the first
/// unknown key, wrong type or refused value in reading order otherwise.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let table = parse_table(text)?;
    blocks::value::check_keys(&table, TOP_LEVEL_KEYS, "")?;
    let run = run::read_run_settings(&table)?;
    let roles = roles::read_roles(&table)?;
    let harnesses = harnesses::read_harnesses(&table)?;
    let checks = checks::read_checks(&table)?;
    let lists = lists::read_lists(&table)?;
    Ok(Config {
        max_concurrency: run.max_concurrency,
        timeouts: run.timeouts,
        vcs: run.vcs,
        executor: roles.executor,
        planner: roles.planner,
        planner_named: table.contains_key("planner"),
        validator: roles.validator,
        pi: harnesses.pi,
        agy: harnesses.agy,
        opencode: harnesses.opencode,
        codex: harnesses.codex,
        claude: harnesses.claude,
        limits: checks.limits,
        gates: checks.gates,
        planning: checks.planning,
        banned_words: lists.banned_words,
        traceability: lists.traceability,
        land: lists.land,
        watch: lists.watch,
        autopilot: lists.autopilot,
        format: lists.format,
        retry: lists.retry,
        serve: lists.serve,
        notices: lists.notices,
        state: lists.state,
    })
}

/// Parses `osq.toml` text as a TOML table.
///
/// # Errors
///
/// Returns `ConfigError::Syntax` when the text is not valid TOML.
fn parse_table(text: &str) -> Result<toml::Table, ConfigError> {
    text.parse()
        .map_err(|error: toml::de::Error| ConfigError::Syntax {
            message: error.to_string(),
        })
}
