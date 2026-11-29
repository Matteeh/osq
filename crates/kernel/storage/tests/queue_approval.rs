//! Proves the queue approval record's bytes and each item's approval, and the
//! hashes queue entries carry.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{
    ItemApproval, QueueApproval, QueueApprovalEntry, QueueEntry, QueueTitle, item_approval,
    read_queue_approval, read_queue_entries, read_queue_titles, write_queue_approval,
};

/// The approval time every fixture row uses.
const APPROVED_AT: &str = "2026-11-22T10:00:00.000Z";

/// A fresh temporary project root named after the test and row.
fn temp_root(test: &str, row: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("queue_approval")
        .join(test)
        .join(row);
    let _ = fs::remove_dir_all(&root);
    root
}

/// Writes a text as the project's queue approval record.
fn write_record(root: &Path, text: &str) {
    let folder = root.join("openspec").join(".run");
    fs::create_dir_all(&folder).expect("create the record folder");
    fs::write(folder.join("queue-approval.md"), text).expect("write the record");
}

/// Writes a text as the project's queue.
fn write_queue(root: &Path, text: &str) {
    let folder = root.join("openspec");
    fs::create_dir_all(&folder).expect("create the queue folder");
    fs::write(folder.join("queue.md"), text).expect("write the queue");
}

/// One entry pair as a row writes it.
fn entry(slug: &str, hash: &str) -> QueueApprovalEntry {
    QueueApprovalEntry {
        slug: String::from(slug),
        hash: String::from(hash),
    }
}

/// One row of "Queue approval records match TypeScript".
struct Row {
    /// The fixture file's name.
    file: &'static str,
    /// The fixture's bytes, printed by TypeScript's `writeQueueApproval`.
    fixture: &'static str,
    /// The fixture's own `sha256:` hash.
    hash: &'static str,
    /// The approver written.
    approver: &'static str,
    /// The entries written, in the given order.
    given: Vec<QueueApprovalEntry>,
    /// The slugs in the order the written file holds them.
    read_order: Vec<&'static str>,
}

/// The four rows of "Queue approval records match TypeScript".
fn rows() -> Vec<Row> {
    vec![
        Row {
            file: "row-1.md",
            fixture: include_str!("fixtures/queue-approval/row-1.md"),
            hash: "sha256:e16547cce4657cddbcc16b7d682f836afee2eb2720199f976ee8a3a57fb280fc",
            approver: "Ann Example <ann@example.com>",
            given: vec![
                entry("alpha", "sha256:aa"),
                entry("2-b", "sha256:bb"),
                entry("123", "sha256:cc"),
            ],
            read_order: vec!["123", "alpha", "2-b"],
        },
        Row {
            file: "row-2.md",
            fixture: include_str!("fixtures/queue-approval/row-2.md"),
            hash: "sha256:ee793bf007be72a50ad39f099df93cf469f0d1f5a97f62351c17a08c3d7f95ce",
            approver: "",
            given: Vec::new(),
            read_order: Vec::new(),
        },
        Row {
            file: "row-3.md",
            fixture: include_str!("fixtures/queue-approval/row-3.md"),
            hash: "sha256:a7af54e7b6022496b4e73f33af731e4b76718bd4377255b18d15ac71233155d2",
            approver: "Ann: \"Q\" <a@b>",
            given: vec![entry("true", "sha256:dd"), entry("null", "sha256:ee")],
            read_order: vec!["true", "null"],
        },
        Row {
            file: "row-4.md",
            fixture: include_str!("fixtures/queue-approval/row-4.md"),
            hash: "sha256:55a408330fd08951da147e9f5f6a03fe82e9d9db581423490387db62bcc5fe72",
            approver: "x #y",
            given: vec![
                entry("zz", "h"),
                entry("10", "h"),
                entry("2", "h"),
                entry("01", "h"),
                entry("4294967295", "h"),
                entry("1e3", "h"),
                entry("1e-3", "h"),
                entry("0x1f", "h"),
                entry("0o7", "h"),
                entry("0b1", "h"),
                entry("false", "h"),
                entry("nan", "h"),
                entry("yes", "h"),
                entry("1-2", "h"),
            ],
            read_order: vec![
                "2",
                "10",
                "zz",
                "01",
                "4294967295",
                "1e3",
                "1e-3",
                "0x1f",
                "0o7",
                "0b1",
                "false",
                "nan",
                "yes",
                "1-2",
            ],
        },
    ]
}

/// Proves "Queue approval records match TypeScript" for every row.
///
/// Covers: rust-storage/queue-approval-records-match-typescript
#[test]
fn queue_approval_records_match_typescript() {
    for row in rows() {
        let root = temp_root("match", row.file);
        let written =
            write_queue_approval(&root, &row.given, row.approver, APPROVED_AT).expect("write");
        let path = root.join("openspec").join(".run").join("queue-approval.md");
        let bytes = fs::read_to_string(&path).expect("read the record");
        assert_eq!(bytes, row.fixture, "row {}", row.file);
        assert_eq!(written.approved_at, APPROVED_AT);
        assert_eq!(written.approver, row.approver);
        assert_eq!(written.items, row.given, "row {}", row.file);
        assert_eq!(written.hash, row.hash, "row {}", row.file);

        let read = read_queue_approval(&root).expect("read the record back");
        assert_eq!(read.approved_at, APPROVED_AT);
        assert_eq!(read.approver, row.approver);
        assert_eq!(read.hash, row.hash, "row {}", row.file);
        let slugs: Vec<&str> = read.items.iter().map(|item| item.slug.as_str()).collect();
        assert_eq!(slugs, row.read_order, "row {}", row.file);
        for item in &read.items {
            let expected = row
                .given
                .iter()
                .find(|given| given.slug == item.slug)
                .map(|given| given.hash.as_str())
                .expect("the read item was written");
            assert_eq!(item.hash, expected, "row {}", row.file);
        }
    }
}

/// Proves "Queue approval records that do not read".
///
/// Covers: rust-storage/queue-approval-records-that-do-not-read
#[test]
fn queue_approval_records_that_do_not_read() {
    let texts = [
        "---\napprover: a\nitems: {}\n---\n",
        "---\napproved_at: t\nitems: {}\n---\n",
        "---\napproved_at: t\napprover: a\nitems: []\n---\n",
        "---\napproved_at: t\napprover: a\nitems:\n  a: [x]\n---\n",
        "---\napproved_at: [\n---\n",
        "---\napproved_at: t\napprover: a\nitems:\n  a: 5\n---\n",
    ];
    for (index, text) in texts.iter().enumerate() {
        let root = temp_root("unreadable", &index.to_string());
        write_record(&root, text);
        assert_eq!(read_queue_approval(&root), None, "row {index}");
    }
    let missing = temp_root("unreadable", "missing");
    assert_eq!(read_queue_approval(&missing), None);
}

/// Proves an integer item key reads as its text.
///
/// Covers: rust-storage/queue-approval-records-match-typescript
#[test]
fn integer_item_key_reads_as_text() {
    let root = temp_root("integer_key", "one");
    write_record(
        &root,
        "---\napproved_at: t\napprover: a\nitems:\n  10: h\n---\n",
    );
    let read = read_queue_approval(&root).expect("the record reads");
    assert_eq!(read.items, vec![entry("10", "h")]);
}

/// Proves every slug YAML reads as a non-string is quoted, and no other is.
///
/// Covers: rust-storage/queue-approval-records-match-typescript
#[test]
fn slug_quoting_follows_the_core_schema() {
    let root = temp_root("quoting", "slugs");
    let items = vec![
        entry("zz", "h"),
        entry("0", "h"),
        entry("1e", "h"),
        entry("1ex", "h"),
        entry("0x", "h"),
        entry("0o", "h"),
        entry("0xZZ", "h"),
        entry("0o8", "h"),
        entry("1E3", "h"),
        entry("~", "h"),
        entry("True", "h"),
        entry("1e3", "h"),
        entry("0x1f", "h"),
        entry("0o7", "h"),
        entry("true", "h"),
    ];
    write_queue_approval(&root, &items, "a", APPROVED_AT).expect("write the record");
    let bytes = fs::read_to_string(root.join("openspec").join(".run").join("queue-approval.md"))
        .expect("read the record");
    let expected = "---\napproved_at: 2026-11-22T10:00:00.000Z\napprover: a\nitems:\n  \
\"0\": h\n  zz: h\n  1e: h\n  1ex: h\n  0x: h\n  0o: h\n  0xZZ: h\n  0o8: h\n  1E3: h\n  ~: h\n  \
True: h\n  \"1e3\": h\n  \"0x1f\": h\n  \"0o7\": h\n  \"true\": h\n---\n";
    assert_eq!(bytes, expected);
}

/// Proves "Item approval" for every row.
///
/// Covers: rust-storage/item-approval
#[test]
fn item_approval_compares_the_recorded_hash() {
    let approved = QueueApproval {
        approved_at: String::from(APPROVED_AT),
        approver: String::new(),
        items: vec![entry("a", "sha256:1")],
        hash: String::from("sha256:0"),
    };
    let other = QueueApproval {
        approved_at: String::from(APPROVED_AT),
        approver: String::new(),
        items: vec![entry("b", "sha256:1")],
        hash: String::from("sha256:0"),
    };
    let changed = QueueApproval {
        approved_at: String::from(APPROVED_AT),
        approver: String::new(),
        items: vec![entry("a", "sha256:2")],
        hash: String::from("sha256:0"),
    };
    assert_eq!(
        item_approval(None, "a", "sha256:1"),
        ItemApproval::Unapproved
    );
    assert_eq!(
        item_approval(Some(&other), "a", "sha256:1"),
        ItemApproval::Unapproved
    );
    assert_eq!(
        item_approval(Some(&approved), "a", "sha256:1"),
        ItemApproval::Approved
    );
    assert_eq!(
        item_approval(Some(&changed), "a", "sha256:1"),
        ItemApproval::Changed
    );
}

/// Proves "Queue entries carry their hash".
///
/// Covers: rust-storage/queue-entries-carry-their-hash
#[test]
fn queue_entries_carry_their_hash() {
    let root = temp_root("entries", "one");
    write_queue(
        &root,
        "# q\n\n## [a] First item\n\nDepends on: nothing\n\nA brief.\n",
    );
    let expected = QueueEntry {
        slug: String::from("a"),
        title: String::from("First item"),
        hash: String::from(
            "sha256:c35d97849fbe6b40784be4564395126955b5465cb25c063c92e0a37cd2609dcb",
        ),
    };
    assert_eq!(read_queue_entries(&root), vec![expected]);
    assert_eq!(
        read_queue_titles(&root),
        vec![QueueTitle {
            slug: String::from("a"),
            title: String::from("First item"),
        }]
    );
}

/// Proves "Unreadable queue has no entries".
///
/// Covers: rust-storage/unreadable-queue-has-no-entries
#[test]
fn unreadable_queue_has_no_entries() {
    let missing = temp_root("unreadable_queue", "missing");
    assert_eq!(read_queue_entries(&missing), Vec::new());
    assert_eq!(read_queue_titles(&missing), Vec::new());

    let broken = temp_root("unreadable_queue", "broken");
    write_queue(
        &broken,
        "## [Bad Slug] Broken\n\nDepends on: nothing\n\nY.\n",
    );
    assert_eq!(read_queue_entries(&broken), Vec::new());
    assert_eq!(read_queue_titles(&broken), Vec::new());
}
