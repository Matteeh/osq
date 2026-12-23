//! Reading and writing the queue approval record, `openspec/.run/queue-approval.md`.
//!
//! The record maps every queue item's slug to the hash of its raw queue section
//! at approval time, in queue order, and its own hash is the `sha256:` of the
//! file's text. The bytes match TypeScript's `writeQueueApproval`, so either osq
//! reads the other's record.
//!
//! Implements: rust-storage/queue-approval-record

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use osq_kernel_specs::parse_frontmatter;
use sha2::{Digest, Sha256};
use yaml_rust2::yaml::{Hash, Yaml};

use crate::write::write_durable;

/// The first value JavaScript does not order as an object's integer key.
const MAX_INTEGER_KEY: u64 = 4_294_967_295;

/// One queue item's slug and the hash of its section at approval time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueApprovalEntry {
    /// The item's slug.
    pub slug: String,
    /// The item's raw-section hash at approval time.
    pub hash: String,
}

/// One `.run/queue-approval.md` record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueApproval {
    /// The ISO time the queue was approved.
    pub approved_at: String,
    /// The git user as `Name <email>`, or empty without one.
    pub approver: String,
    /// Each item's slug and hash, in the record's order.
    pub items: Vec<QueueApprovalEntry>,
    /// `sha256:` and the hex SHA-256 of the file's text.
    pub hash: String,
}

/// How one queue item stands against the queue approval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemApproval {
    /// The recorded hash equals the item's current hash.
    Approved,
    /// The record names the item with another hash.
    Changed,
    /// There is no record, or it names no such item.
    Unapproved,
}

/// Writes the queue approval record through `write_durable` and returns it.
///
/// # Errors
///
/// Returns the error of creating `openspec/.run/` or of the durable write.
///
/// Implements: rust-storage/queue-approval-record
pub fn write_queue_approval(
    project_root: &Path,
    items: &[QueueApprovalEntry],
    approver: &str,
    approved_at: &str,
) -> io::Result<QueueApproval> {
    let folder = project_root.join("openspec").join(".run");
    fs::create_dir_all(&folder)?;
    let text = approval_text(items, approver, approved_at);
    write_durable(&folder.join("queue-approval.md"), text.as_bytes())?;
    Ok(QueueApproval {
        approved_at: approved_at.to_owned(),
        approver: approver.to_owned(),
        items: items.to_vec(),
        hash: text_hash(&text),
    })
}

/// Reads `<project_root>/openspec/.run/queue-approval.md`.
///
/// Implements: rust-storage/queue-approval-record
#[must_use]
pub fn read_queue_approval(project_root: &Path) -> Option<QueueApproval> {
    let path = project_root
        .join("openspec")
        .join(".run")
        .join("queue-approval.md");
    let content = fs::read_to_string(path).ok()?;
    parse_approval(&content)
}

/// One item's approval: `Unapproved` without a record or with the slug absent,
/// `Approved` when the recorded hash matches, and `Changed` otherwise.
///
/// Implements: rust-storage/queue-approval-record
#[must_use]
pub fn item_approval(approval: Option<&QueueApproval>, slug: &str, hash: &str) -> ItemApproval {
    let Some(approval) = approval else {
        return ItemApproval::Unapproved;
    };
    match approval.items.iter().find(|entry| entry.slug == slug) {
        None => ItemApproval::Unapproved,
        Some(entry) if entry.hash == hash => ItemApproval::Approved,
        Some(_) => ItemApproval::Changed,
    }
}

/// The exact text of the record TypeScript writes.
fn approval_text(items: &[QueueApprovalEntry], approver: &str, approved_at: &str) -> String {
    let mut text = String::from("---\n");
    let _ = writeln!(text, "approved_at: {}", yaml_string(approved_at));
    let _ = writeln!(text, "approver: {}", yaml_string(approver));
    if items.is_empty() {
        text.push_str("items: {}\n");
    } else {
        text.push_str("items:\n");
        for entry in ordered(items) {
            let _ = writeln!(text, "  {}: {}", yaml_key(&entry.slug), entry.hash);
        }
    }
    text.push_str("---\n");
    text
}

/// The entries in JavaScript's object-key order: integer-like slugs first.
fn ordered(items: &[QueueApprovalEntry]) -> Vec<&QueueApprovalEntry> {
    let mut integers: Vec<(u64, &QueueApprovalEntry)> = items
        .iter()
        .filter_map(|entry| integer_key(&entry.slug).map(|value| (value, entry)))
        .collect();
    integers.sort_by_key(|(value, _)| *value);
    let mut ordered: Vec<&QueueApprovalEntry> =
        integers.into_iter().map(|(_, entry)| entry).collect();
    ordered.extend(
        items
            .iter()
            .filter(|entry| integer_key(&entry.slug).is_none()),
    );
    ordered
}

/// The numeric value of a canonical decimal slug below `MAX_INTEGER_KEY`.
fn integer_key(slug: &str) -> Option<u64> {
    if slug.is_empty() || (slug.len() > 1 && slug.starts_with('0')) {
        return None;
    }
    if !slug.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let value = slug.parse::<u64>().ok()?;
    (value < MAX_INTEGER_KEY).then_some(value)
}

/// A slug written as a YAML key: quoted when YAML's core schema reads it as a
/// non-string, plain otherwise.
fn yaml_key(slug: &str) -> String {
    if needs_quotes(slug) {
        format!("\"{slug}\"")
    } else {
        slug.to_owned()
    }
}

/// Whether YAML's core schema reads `slug` as something other than a string.
fn needs_quotes(slug: &str) -> bool {
    matches!(slug, "true" | "false" | "null")
        || all_digits(slug)
        || is_hex(slug)
        || is_octal(slug)
        || is_exponent(slug)
}

/// Whether text is one or more ASCII digits.
fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether text is `0x` and one or more ASCII hexadecimal digits.
fn is_hex(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("0x") else {
        return false;
    };
    !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Whether text is `0o` and one or more octal digits.
fn is_octal(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("0o") else {
        return false;
    };
    !rest.is_empty() && rest.bytes().all(|byte| (b'0'..=b'7').contains(&byte))
}

/// Whether text is digits, `e`, an optional `-` and digits.
fn is_exponent(text: &str) -> bool {
    let Some((mantissa, exponent)) = text.split_once('e') else {
        return false;
    };
    let digits = exponent.strip_prefix('-').unwrap_or(exponent);
    all_digits(mantissa) && all_digits(digits)
}

/// A string value written as the `yaml` package writes it.
pub(super) fn yaml_string(value: &str) -> String {
    if value.is_empty() {
        return String::from("\"\"");
    }
    if needs_quotes(value) {
        return format!("\"{value}\"");
    }
    if is_plain(value) {
        return value.to_owned();
    }
    if value.contains('#') {
        serde_json::to_string(value).expect("a string always serializes as a JSON string")
    } else {
        format!("'{}'", value.replace('\'', "''"))
    }
}

/// Whether the `yaml` package writes `value` as a plain scalar.
fn is_plain(value: &str) -> bool {
    value.trim() == value && !value.contains(": ") && !value.contains(" #")
}

/// `sha256:` and the lowercase hex SHA-256 of a text.
fn text_hash(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut hash = String::from("sha256:");
    for byte in digest {
        let _ = write!(hash, "{byte:02x}");
    }
    hash
}

/// Parses a record's text, or `None` when it does not read.
fn parse_approval(content: &str) -> Option<QueueApproval> {
    let frontmatter = parse_frontmatter(content).ok()?;
    let approved_at = string_field(&frontmatter.data, "approved_at")?;
    let approver = string_field(&frontmatter.data, "approver")?;
    let Yaml::Hash(mapping) = frontmatter.data.get(&Yaml::String(String::from("items")))? else {
        return None;
    };
    let mut items = Vec::new();
    for (key, value) in mapping {
        let slug = key_text(key)?;
        let Yaml::String(hash) = value else {
            return None;
        };
        items.push(QueueApprovalEntry {
            slug,
            hash: hash.clone(),
        });
    }
    Some(QueueApproval {
        approved_at,
        approver,
        items,
        hash: text_hash(content),
    })
}

/// A top-level frontmatter key's string value, or `None` without one.
fn string_field(data: &Hash, key: &str) -> Option<String> {
    match data.get(&Yaml::String(key.to_owned()))? {
        Yaml::String(text) => Some(text.clone()),
        _ => None,
    }
}

/// An item key's text, string or integer, or `None` for another kind.
fn key_text(key: &Yaml) -> Option<String> {
    match key {
        Yaml::String(text) => Some(text.clone()),
        Yaml::Integer(number) => Some(number.to_string()),
        _ => None,
    }
}
