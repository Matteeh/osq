//! Proves the stacked approval circle rule: which stacked approvals wait for
//! each other, which folder breaks the circle, and the circle's texts, every
//! row of the rust-core "Circles of stacked approvals" and "Circle texts"
//! scenarios.

use std::collections::BTreeMap;

use osq_core::{StackCircle, StackedOnLine, parse_stacked_on, stack_circles};

/// Builds a stacked folder map from row entries written `folder: lines`.
fn stacked(entries: &[&str]) -> BTreeMap<String, Vec<StackedOnLine>> {
    let mut map = BTreeMap::new();
    for entry in entries {
        let (folder, rest) = entry
            .split_once(':')
            .expect("a row entry holds a folder and a colon");
        let lines = rest
            .split(';')
            .filter(|line| !line.trim().is_empty())
            .flat_map(parse_stacked_on)
            .collect();
        map.insert(folder.trim().to_owned(), lines);
    }
    map
}

/// Turns row names into owned strings.
fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Builds the expected circle from its folders, reject and starts.
fn circle(folders: &[&str], reject: &str, starts: &[&str]) -> StackCircle {
    StackCircle {
        folders: owned(folders),
        reject: reject.to_owned(),
        starts: owned(starts),
    }
}

/// Proves every row of "Circles of stacked approvals".
///
/// Covers: rust-core/circles-of-stacked-approvals
#[test]
fn circles_of_stacked_approvals() {
    let rows: [(&[&str], Vec<StackCircle>); 8] = [
        (
            &[
                "404-a: 407-d x overlap c",
                "405-b: 404-a x",
                "406-c: 405-b x",
                "407-d: 406-c x",
            ],
            vec![circle(
                &["404-a", "405-b", "406-c", "407-d"],
                "407-d",
                &["404-a"],
            )],
        ),
        (&["001-a: 002-b x", "002-b:"], Vec::new()),
        (&["001-a: 009-z x overlap c"], Vec::new()),
        (
            &["001-a: 002-b x", "002-b: 001-a x"],
            vec![circle(&["001-a", "002-b"], "001-a", &[])],
        ),
        (
            &["001-a: 002-b x overlap c", "002-b: 001-a x overlap c"],
            vec![circle(&["001-a", "002-b"], "001-a", &["002-b"])],
        ),
        (
            &[
                "001-a: 002-b x overlap c",
                "002-b: 001-a x overlap c",
                "003-c: 001-a x",
            ],
            vec![circle(&["001-a", "002-b"], "002-b", &["001-a"])],
        ),
        (
            &[
                "001-a: 003-c x overlap c",
                "002-b: 003-c x overlap c",
                "003-c: 001-a x; 002-b x",
            ],
            vec![circle(
                &["001-a", "002-b", "003-c"],
                "003-c",
                &["001-a", "002-b"],
            )],
        ),
        (
            &[
                "001-a: 002-b x",
                "002-b: 001-a x",
                "003-c: 004-d x overlap c",
                "004-d: 003-c x",
            ],
            vec![
                circle(&["001-a", "002-b"], "001-a", &[]),
                circle(&["003-c", "004-d"], "004-d", &["003-c"]),
            ],
        ),
    ];
    for (entries, expected) in rows {
        assert_eq!(
            stack_circles(stacked(entries)),
            expected,
            "entries {entries:?}"
        );
    }
}

/// Proves a circle that leads to another circle keeps them apart.
///
/// Covers: rust-core/circles-of-stacked-approvals
#[test]
fn one_way_reach_keeps_circles_apart() {
    let circles = stack_circles(stacked(&[
        "001-a: 002-b x; 003-c x",
        "002-b: 001-a x",
        "003-c: 004-d x",
        "004-d: 003-c x",
    ]));
    assert_eq!(
        circles,
        vec![
            circle(&["001-a", "002-b"], "001-a", &[]),
            circle(&["003-c", "004-d"], "003-c", &[]),
        ]
    );
}

/// Proves every row of "Circle texts".
///
/// Covers: rust-core/circle-texts
#[test]
fn circle_texts() {
    let first = stack_circles(stacked(&[
        "404-a: 407-d x overlap c",
        "405-b: 404-a x",
        "406-c: 405-b x",
        "407-d: 406-c x",
    ]));
    let fourth = stack_circles(stacked(&["001-a: 002-b x", "002-b: 001-a x"]));
    let greek = stack_circles(stacked(&[
        "alpha: beta x overlap c",
        "beta: alpha x overlap c",
    ]));
    let rows = [
        (
            first.first().expect("the first row has one circle"),
            "osq reject 407 --reason \"waits in a circle\"",
            "404, 405, 406, 407 wait for each other; after this command, wait for 404 to start, then approve 407 again",
        ),
        (
            fourth.first().expect("the fourth row has one circle"),
            "osq reject 001 --reason \"waits in a circle\"",
            "001, 002 wait for each other; after this command, change what 001 waits for, then approve it again",
        ),
        (
            greek.first().expect("the greek circle has one circle"),
            "osq reject alpha --reason \"waits in a circle\"",
            "alpha, beta wait for each other; after this command, wait for beta to start, then approve alpha again",
        ),
    ];
    for (found, command, detail) in rows {
        assert_eq!(found.command(), command);
        assert_eq!(found.detail(), detail);
    }
}
