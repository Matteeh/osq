//! Proves the conversation read from a change's planner stream.

use std::fs;
use std::path::Path;

use osq_kernel_storage::{Speaker, read_planner_talk};

/// Proves the messages of a planner stream, and that damage hides nothing else.
///
/// Covers: rust-storage/messages-of-a-planner-stream
#[test]
fn messages_of_a_planner_stream() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("planner_talk");
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(read_planner_talk(&folder), []);

    let events = folder.join(".run/events");
    fs::create_dir_all(&events).expect("the events folder is created");
    let line = |kind: &str, minute: u32, data: &str| {
        format!(
            r#"{{"type":"{kind}","timestamp":"2026-10-21T12:0{minute}:00.000Z","data":{data}}}"#
        )
    };
    let stream = [
        line("text", 0, r#"{"text":"From before"}"#),
        line("plan_asked", 1, r#"{"notes":"Make it small"}"#),
        line("text", 2, r#"{"text":"Reading"}"#),
        line("tool", 2, r#"{"tool":"read","summary":"x"}"#),
        String::from("{damaged"),
        line("text", 3, r#"{"text":"Done"}"#),
        line("plan_asked", 4, r#"{"notes":null}"#),
        line("plan_asked", 5, r#"{"notes":"Why?"}"#),
    ]
    .join("\n");
    fs::write(events.join("planner.jsonl"), stream).expect("the stream is written");

    let messages: Vec<_> = read_planner_talk(&folder)
        .into_iter()
        .map(|message| (message.from, message.text, message.at))
        .collect();
    let at = |minute: u32| format!("2026-10-21T12:0{minute}:00.000Z");
    assert_eq!(
        messages,
        [
            (Speaker::Planner, "From before".to_owned(), at(0)),
            (Speaker::Person, "Make it small".to_owned(), at(1)),
            (Speaker::Planner, "Done".to_owned(), at(3)),
            (Speaker::Person, "Why?".to_owned(), at(5)),
        ]
    );
}
