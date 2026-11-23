//! Reading and writing a change folder's `.run/plan-run.md` record.
//!
//! The bytes are TypeScript's: `outcome`, `changed`, `at`, then `pid` and
//! `hash` only when set, and the failure output or lint errors as the body.
//!
//! Implements: rust-storage/plan-run-record

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use osq_core::event::AutoSteerOutcome;
use osq_kernel_specs::parse_frontmatter;
use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

use super::seal::change_folder_seal;
use crate::write::write_durable;

/// The body a `running` record reads as once its process is gone.
const INTERRUPTED: &str = "interrupted: the planner process stopped";

/// One `.run/plan-run.md` record.
///
/// Implements: rust-storage/plan-run-record
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanRunRecord {
    /// The planner run's outcome.
    pub outcome: AutoSteerOutcome,
    /// Change-folder-relative paths the planner added, changed or removed.
    pub changed: Vec<String>,
    /// ISO time: the start while `running`, else the end.
    pub at: String,
    /// The planner process, while the outcome is `running`.
    pub pid: Option<u32>,
    /// The change folder's seal, once finished.
    pub hash: Option<String>,
    /// Failure output or one lint error line, once finished.
    pub detail: Option<String>,
}

/// Reads a change folder's `.run/plan-run.md`, or `None` when it does not read.
///
/// Implements: rust-storage/plan-run-record
#[must_use]
pub fn read_plan_run_record(folder: &Path) -> Option<PlanRunRecord> {
    let content = fs::read_to_string(record_path(folder)).ok()?;
    parse_record(&content)
}

/// Writes a change folder's `.run/plan-run.md` with TypeScript's bytes.
///
/// # Errors
///
/// Returns the error of creating `.run/` or of the durable write.
///
/// Implements: rust-storage/plan-run-record
pub fn write_plan_run(folder: &Path, record: &PlanRunRecord) -> io::Result<()> {
    let run = folder.join(".run");
    fs::create_dir_all(&run)?;
    write_durable(&run.join("plan-run.md"), render(record).as_bytes())
}

/// Gives the planner run that counts for an unapproved change.
///
/// `None` when the folder holds `.run/approved` or no record. A `running`
/// record counts only while its process lives; otherwise it reads as `failed`
/// with the interrupted detail, and the file is left unchanged. Any other
/// record counts only while its `hash` equals the folder's seal.
///
/// Implements: rust-storage/plan-run-record
#[must_use]
pub fn read_plan_run(folder: &Path, proc_root: &Path) -> Option<PlanRunRecord> {
    if folder.join(".run").join("approved").exists() {
        return None;
    }
    let record = read_plan_run_record(folder)?;
    if record.outcome == AutoSteerOutcome::Running {
        Some(running_or_interrupted(record, proc_root))
    } else {
        sealed_record(folder, record)
    }
}

/// `<folder>/.run/plan-run.md`.
fn record_path(folder: &Path) -> PathBuf {
    folder.join(".run").join("plan-run.md")
}

/// A running record when its process lives, else the interrupted failure.
fn running_or_interrupted(record: PlanRunRecord, proc_root: &Path) -> PlanRunRecord {
    if let Some(pid) = record.pid
        && proc_root.join(pid.to_string()).exists()
    {
        return record;
    }
    PlanRunRecord {
        outcome: AutoSteerOutcome::Failed,
        changed: record.changed,
        at: record.at,
        pid: None,
        hash: record.hash,
        detail: Some(INTERRUPTED.to_owned()),
    }
}

/// A finished record, only while its hash is the folder's current seal.
fn sealed_record(folder: &Path, record: PlanRunRecord) -> Option<PlanRunRecord> {
    let seal = change_folder_seal(folder).ok()?;
    (record.hash.as_deref() == Some(seal.as_str())).then_some(record)
}

/// Reads one record's text, or `None` when its frontmatter or a field is wrong.
fn parse_record(content: &str) -> Option<PlanRunRecord> {
    let frontmatter = parse_frontmatter(content).ok()?;
    let data = &frontmatter.data;
    let outcome = outcome_of(string_field(data, "outcome")?.as_str())?;
    let changed = string_list(data, "changed")?;
    let at = string_field(data, "at")?;
    let pid = data
        .get(&Yaml::String(String::from("pid")))
        .and_then(Yaml::as_i64)
        .and_then(|pid| u32::try_from(pid).ok());
    let hash = data
        .get(&Yaml::String(String::from("hash")))
        .and_then(Yaml::as_str)
        .map(str::to_owned);
    let body = &frontmatter.body;
    let detail = if body.trim().is_empty() {
        None
    } else {
        Some(body.strip_suffix('\n').unwrap_or(body).to_owned())
    };
    Some(PlanRunRecord {
        outcome,
        changed,
        at,
        pid,
        hash,
        detail,
    })
}

/// A top-level frontmatter string, or `None` for a missing or other value.
fn string_field(data: &Hash, key: &str) -> Option<String> {
    data.get(&Yaml::String(key.to_owned()))
        .and_then(Yaml::as_str)
        .map(str::to_owned)
}

/// A top-level frontmatter list of strings, or `None` for any other value.
fn string_list(data: &Hash, key: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for item in data.get(&Yaml::String(key.to_owned()))?.as_vec()? {
        out.push(item.as_str()?.to_owned());
    }
    Some(out)
}

/// The outcome whose text is `text`, or `None` for any other text.
fn outcome_of(text: &str) -> Option<AutoSteerOutcome> {
    AutoSteerOutcome::ALL
        .into_iter()
        .find(|outcome| outcome.as_str() == text)
}

/// One record's file text, as TypeScript's `writePlanRunRecord` writes it.
fn render(record: &PlanRunRecord) -> String {
    let mut text = String::from("---\n");
    let _ = writeln!(text, "outcome: {}", record.outcome.as_str());
    if record.changed.is_empty() {
        text.push_str("changed: []\n");
    } else {
        text.push_str("changed:\n");
        for path in &record.changed {
            let _ = writeln!(text, "  - {}", scalar(path));
        }
    }
    let _ = writeln!(text, "at: {}", scalar(&record.at));
    if let Some(pid) = record.pid {
        let _ = writeln!(text, "pid: {pid}");
    }
    if let Some(hash) = &record.hash {
        let _ = writeln!(text, "hash: {}", scalar(hash));
    }
    text.push_str("---\n");
    if let Some(detail) = &record.detail
        && !detail.is_empty()
    {
        text.push_str(detail);
        if !detail.ends_with('\n') {
            text.push('\n');
        }
    }
    text
}

/// A frontmatter string value, plainly when it is plain-safe and quoted else.
fn scalar(value: &str) -> String {
    if plain_safe(value) {
        value.to_owned()
    } else {
        let mut out = String::from("\"");
        for character in value.chars() {
            match character {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                other if other.is_control() => {
                    write_control(&mut out, other);
                }
                other => out.push(other),
            }
        }
        out.push('"');
        out
    }
}

/// Whether the yaml package writes `value` without quotes.
fn plain_safe(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with(' ')
        && !value.ends_with(' ')
        && !value.contains(": ")
        && !value.contains(" #")
        && !value.starts_with([
            '-', '?', ':', ',', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '\'', '"', '%',
            '@', '`',
        ])
        && !value.ends_with(':')
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '.' | '_' | '/' | '-' | '+' | ':' | '@' | ' ')
        })
        && !is_reserved_word(value)
}

/// Whether the yaml package reads the text as a boolean, null or number.
fn is_reserved_word(value: &str) -> bool {
    matches!(
        value,
        "null"
            | "Null"
            | "NULL"
            | "true"
            | "True"
            | "TRUE"
            | "false"
            | "False"
            | "FALSE"
            | ".inf"
            | ".Inf"
            | ".INF"
            | ".nan"
            | ".NaN"
            | ".NAN"
    ) || value.parse::<i64>().is_ok()
        || value.parse::<f64>().is_ok()
        || is_radix_number(value)
}

/// Writes one control character as yaml escapes it: `\x01` under 256, else `\u0001`.
fn write_control(out: &mut String, character: char) {
    let code = u32::from(character);
    if code <= 0xff {
        let _ = write!(out, "\\x{code:02x}");
    } else {
        let _ = write!(out, "\\u{code:04x}");
    }
}

/// Whether the text is a `0o` octal or `0x` hexadecimal integer.
fn is_radix_number(value: &str) -> bool {
    if let Some(digits) = value.strip_prefix("0x") {
        return !digits.is_empty()
            && digits
                .chars()
                .all(|character| character.is_ascii_hexdigit());
    }
    let Some(digits) = value.strip_prefix("0o") else {
        return false;
    };
    !digits.is_empty()
        && digits
            .chars()
            .all(|character| matches!(character, '0'..='7'))
}
