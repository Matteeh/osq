//! The `recertification` and `regressed` events the audit appends.

use osq_core::FeatureError;
use osq_core::event::{Event, parse_event_line};

use super::json;
use super::label::Attribution;
use super::marker::SCOPE_RESOLVER;

/// The facts a `recertification` event records.
pub(crate) struct Recertified<'a> {
    /// The recertified task.
    pub(crate) task: &'a str,
    /// The decorated differing paths.
    pub(crate) differing: &'a [String],
    /// Each decorated path and its writer.
    pub(crate) attribution: &'a [Attribution],
    /// The task's verify command.
    pub(crate) command: &'a str,
    /// The verify's exit code.
    pub(crate) exit_code: i64,
    /// The verify's output tail.
    pub(crate) output: &'a str,
    /// Whether the verify timed out.
    pub(crate) timed_out: bool,
    /// The done marker's recorded hash.
    pub(crate) recorded_hash: &'a str,
    /// The tree's current scope hash.
    pub(crate) current_hash: &'a str,
}

/// The facts a `regressed` event records.
pub(crate) struct Regressed<'a> {
    /// The regressed task.
    pub(crate) task: &'a str,
    /// The decorated differing paths.
    pub(crate) differing: &'a [String],
    /// Each decorated path and its writer.
    pub(crate) attribution: &'a [Attribution],
    /// The done marker's recorded hash.
    pub(crate) recorded_hash: &'a str,
    /// The tree's current scope hash.
    pub(crate) current_hash: &'a str,
    /// The task's verify command.
    pub(crate) command: &'a str,
    /// The verify's exit code.
    pub(crate) exit_code: i64,
    /// The verify's duration in seconds.
    pub(crate) duration: &'a str,
    /// Whether the verify timed out.
    pub(crate) timed_out: bool,
    /// Whether the verify passed.
    pub(crate) verification_passed: bool,
    /// The verify's output tail.
    pub(crate) output: &'a str,
    /// The done marker's resolver version, or none when absent.
    pub(crate) recorded_resolver: Option<i64>,
}

/// Builds one automatic passing `recertification` event.
pub(crate) fn recertification(data: &Recertified<'_>) -> Result<Event, FeatureError> {
    let line = format!(
        "{{\"type\":\"recertification\",\"timestamp\":\"\",\"data\":{{\"task\":{},\"outcome\":\"passed\",\"differingPaths\":{},\"attribution\":{},\"command\":{},\"exitCode\":{},\"output\":{},\"timedOut\":{},\"recordedHash\":{},\"currentHash\":{},\"automatic\":true}}}}",
        json::string(data.task),
        json::strings(data.differing),
        json::attribution(data.attribution),
        json::string(data.command),
        data.exit_code,
        json::string(data.output),
        data.timed_out,
        json::string(data.recorded_hash),
        json::string(data.current_hash),
    );
    parse(&line)
}

/// Builds one `scope_regression` `regressed` event.
pub(crate) fn regressed(data: &Regressed<'_>) -> Result<Event, FeatureError> {
    let resolver = data
        .recorded_resolver
        .map_or_else(|| "null".to_owned(), |value| value.to_string());
    let line = format!(
        "{{\"type\":\"regressed\",\"timestamp\":\"\",\"data\":{{\"task\":{},\"reason\":\"scope_regression\",\"differingPaths\":{},\"attribution\":{},\"recordedHash\":{},\"currentHash\":{},\"command\":{},\"exitCode\":{},\"duration\":{},\"output\":{},\"timedOut\":{},\"verificationPassed\":{},\"recordedResolver\":{},\"currentResolver\":{}}}}}",
        json::string(data.task),
        json::strings(data.differing),
        json::attribution(data.attribution),
        json::string(data.recorded_hash),
        json::string(data.current_hash),
        json::string(data.command),
        data.exit_code,
        data.duration,
        json::string(data.output),
        data.timed_out,
        data.verification_passed,
        resolver,
        SCOPE_RESOLVER,
    );
    parse(&line)
}

/// Parses a generated event line into its typed event.
fn parse(line: &str) -> Result<Event, FeatureError> {
    parse_event_line(line)
        .map(|envelope| envelope.event)
        .map_err(|error| FeatureError::failed("run", error.to_string()))
}
