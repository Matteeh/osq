//! Text rules for docs pages: comments, whitespace, sentences and goals.

/// Collapses every whitespace run to one space and trims both ends.
pub(super) fn collapse_whitespace(text: &str) -> String {
    let mut collapsed = String::new();
    let mut in_whitespace = false;
    for character in text.chars() {
        if character.is_whitespace() || character == '\u{feff}' {
            in_whitespace = true;
            continue;
        }
        if in_whitespace && !collapsed.is_empty() {
            collapsed.push(' ');
        }
        in_whitespace = false;
        collapsed.push(character);
    }
    collapsed
}

/// Replaces every HTML comment with one space, leaving an unclosed one alone.
pub(super) fn strip_comments(text: &str) -> String {
    let mut stripped = String::with_capacity(text.len());
    let mut remaining = text;
    while let Some((before, after_open)) = remaining.split_once("<!--") {
        stripped.push_str(before);
        let Some((_, after_close)) = after_open.split_once("-->") else {
            stripped.push_str("<!--");
            stripped.push_str(after_open);
            return stripped;
        };
        stripped.push(' ');
        remaining = after_close;
    }
    stripped.push_str(remaining);
    stripped
}

/// The sentences of `text`, whitespace collapsed.
pub(super) fn sentences(text: &str) -> Vec<String> {
    let collapsed = collapse_whitespace(text);
    if collapsed.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut current = String::new();
    let mut chars = collapsed.chars().peekable();
    while let Some(character) = chars.next() {
        current.push(character);
        let ends =
            matches!(character, '.' | '!' | '?') && chars.peek().is_none_or(|next| *next == ' ');
        if ends {
            found.push(std::mem::take(&mut current));
            if chars.peek() == Some(&' ') {
                chars.next();
            }
        }
    }
    if !current.is_empty() {
        found.push(current);
    }
    found
}

/// The first sentence that holds `SHALL`, else the first sentence.
pub(super) fn shall_sentence(body: &str) -> String {
    let found = sentences(&strip_comments(body));
    found
        .iter()
        .find(|sentence| sentence.contains("SHALL"))
        .cloned()
        .or_else(|| found.first().cloned())
        .unwrap_or_default()
}

/// The first sentence of a goal, whitespace collapsed, or empty text.
pub(super) fn first_sentence(text: &str) -> String {
    let collapsed = collapse_whitespace(text);
    if collapsed.is_empty() {
        return String::new();
    }
    let mut chars = collapsed.char_indices().peekable();
    while let Some((index, character)) = chars.next() {
        let ends = matches!(character, '.' | '!' | '?')
            && chars.peek().is_none_or(|(_, next)| next.is_whitespace());
        if ends {
            return collapsed[..index + character.len_utf8()].trim().to_owned();
        }
    }
    collapsed
}
