//! Taps over HTTP: the write token, the write proof, tap bodies and the
//! one-at-a-time slot for a project.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::response::Response;
use axum::routing::{MethodRouter, get, post};
use serde_json::{Value, json};

use super::{answers, guard::Guard};
use crate::{Action, ActionResult, Caller, Dispatch, Request};

/// How many random bytes one write token holds.
const TOKEN_BYTES: usize = 32;
/// How many hex digits one write token has.
const TOKEN_HEX_LEN: usize = 64;
/// The largest tap body accepted, in bytes.
const MAX_BODY_BYTES: usize = 1024 * 1024;
/// The header that carries the write token.
const TOKEN_HEADER: &str = "x-osq-token";
/// The lowest safe selector rule: neither `.` nor `..`.
const DOT: &str = ".";
/// The parent selector that must never reach a command.
const DOT_DOT: &str = "..";

/// The server's in-memory write token, as 64 lower-case hex digits.
#[derive(Clone)]
pub(crate) struct Token {
    /// The token text, kept only in memory.
    hex: String,
}

impl Token {
    /// Draws 32 bytes from the operating system's random source as a token.
    ///
    /// # Errors
    ///
    /// Returns the IO error when the system gives no random bytes.
    pub(crate) fn generate() -> io::Result<Self> {
        let mut bytes = [0_u8; TOKEN_BYTES];
        getrandom::fill(&mut bytes).map_err(io::Error::other)?;
        let mut hex = String::with_capacity(TOKEN_HEX_LEN);
        for byte in bytes {
            const DIGITS: &[u8; 16] = b"0123456789abcdef";
            hex.push(char::from(DIGITS[usize::from(byte >> 4)]));
            hex.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
        }
        Ok(Self { hex })
    }

    /// Compares a provided token with this one in a time that hides where
    /// the two differ.
    fn matches(&self, provided: &str) -> bool {
        constant_time_eq(provided.as_bytes(), self.hex.as_bytes())
    }
}

/// Compares two byte strings without stopping at the first difference.
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let mut difference = u8::from(left.len() != right.len());
    let longest = left.len().max(right.len());
    for index in 0..longest {
        let first = left.get(index).copied().unwrap_or(0);
        let second = right.get(index).copied().unwrap_or(0);
        difference |= first ^ second;
    }
    difference == 0 && left.len() == right.len()
}

/// One project's tap slot, held while a tap reads its body or runs.
#[derive(Clone)]
pub(crate) struct TapSlot {
    /// Whether a tap currently holds the project.
    busy: Arc<AtomicBool>,
}

impl TapSlot {
    /// Builds a free slot for one project.
    pub(crate) fn new() -> Self {
        Self {
            busy: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Takes the slot when it is free, giving a value that frees it on drop.
    fn try_acquire(&self) -> Option<TapPlace> {
        self.busy
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| TapPlace { slot: self.clone() })
    }
}

/// The held place of one tap; dropping it frees the project for the next tap.
struct TapPlace {
    /// The slot this place owns.
    slot: TapSlot,
}

impl Drop for TapPlace {
    /// Frees the slot when the place is dropped, even by unwinding.
    fn drop(&mut self) {
        self.slot.busy.store(false, Ordering::Release);
    }
}

/// All that one project's actions route needs for each request.
#[derive(Clone)]
pub(crate) struct Tap {
    /// The door to the features.
    dispatch: Arc<Dispatch>,
    /// The server's write token.
    token: Token,
    /// The project's one-at-a-time slot.
    slot: TapSlot,
    /// The served project name.
    project: String,
    /// The raw path before the change selector.
    prefix: String,
    /// The host and origin guard.
    guard: Guard,
}

impl Tap {
    /// Builds the action state for one project and one path prefix.
    pub(crate) fn new(
        dispatch: Arc<Dispatch>,
        token: Token,
        slot: TapSlot,
        project: String,
        prefix: String,
        guard: Guard,
    ) -> Self {
        Self {
            dispatch,
            token,
            slot,
            project,
            prefix,
            guard,
        }
    }
}

/// Builds the GET and POST routes for one project's tap path.
pub(crate) fn route(tap: Tap) -> MethodRouter {
    let get_tap = tap.clone();
    let get_handler = get(move |headers: HeaderMap, uri: Uri| {
        let tap = get_tap.clone();
        async move { answer_get(tap, &headers, &uri).await }
    });
    let post_handler = post(move |headers: HeaderMap, uri: Uri, body: Body| {
        let tap = tap.clone();
        async move { answer_post(tap, headers, &uri, body).await }
    });
    get_handler.post(post_handler)
}

/// Answers a GET for the change's actions document with the write token.
async fn answer_get(tap: Tap, headers: &HeaderMap, uri: &Uri) -> Response {
    if !tap.guard.optional_origin_allowed(headers) {
        return answers::error(StatusCode::FORBIDDEN, "request refused");
    }
    let Some(change) = selector(uri, &tap.prefix) else {
        return answers::error(StatusCode::BAD_REQUEST, "unsafe change selector");
    };
    let request = Request {
        caller: Caller::Visitor,
        project: tap.project.clone(),
        operation: "actions".to_owned(),
        input: json!({ "change": change }),
    };
    let dispatch = Arc::clone(&tap.dispatch);
    let outcome = tokio::task::spawn_blocking(move || dispatch.run(&request)).await;
    match outcome {
        Err(_) => answers::error(StatusCode::INTERNAL_SERVER_ERROR, "the call stopped"),
        Ok(Err(error)) => answers::dispatch_error(&error),
        Ok(Ok(run)) => match run.result {
            Err(error) => answers::feature_error(&error),
            Ok(reply) => token_document(reply.document, &tap.token),
        },
    }
}

/// Adds the write token as a member of the actions document.
fn token_document(document: Value, token: &Token) -> Response {
    match document {
        Value::Object(mut members) => {
            members.insert("token".to_owned(), Value::String(token.hex.clone()));
            answers::json(StatusCode::OK, &Value::Object(members))
        }
        other => answers::json(StatusCode::OK, &other),
    }
}

/// Answers a POST tap, in the order "Taps over HTTP" gives.
async fn answer_post(tap: Tap, headers: HeaderMap, uri: &Uri, body: Body) -> Response {
    if !proven(&headers, &tap.guard, &tap.token) {
        return answers::error(StatusCode::FORBIDDEN, "write request refused");
    }
    let Some(change) = selector(uri, &tap.prefix) else {
        return answers::error(StatusCode::BAD_REQUEST, "unsafe change selector");
    };
    let Some(place) = tap.slot.try_acquire() else {
        return answers::error(StatusCode::CONFLICT, "another action is running");
    };
    let Ok(bytes) = to_bytes(body, MAX_BODY_BYTES).await else {
        return answers::error(StatusCode::BAD_REQUEST, "body does not read");
    };
    let action = match parse_action(&bytes) {
        Ok(action) => action,
        Err(text) => return answers::error(StatusCode::BAD_REQUEST, text),
    };
    let dispatch = Arc::clone(&tap.dispatch);
    let project = tap.project;
    let outcome = tokio::task::spawn_blocking(move || {
        let _place = place;
        dispatch.act(Caller::Person, &project, &change, &action)
    })
    .await;
    match outcome {
        Err(_) => answers::error(StatusCode::INTERNAL_SERVER_ERROR, "the call stopped"),
        Ok(Err(error)) => answers::dispatch_error(&error),
        Ok(Ok(result)) => tap_answer(result),
    }
}

/// Turns the command's result into the 200 JSON doc of a tap.
fn tap_answer(result: ActionResult) -> Response {
    let error = match result.error {
        Some(message) => json!({ "message": message, "next": null }),
        None => Value::Null,
    };
    answers::json(
        StatusCode::OK,
        &json!({
            "exitCode": result.exit_code,
            "stdout": result.stdout,
            "stderr": result.stderr,
            "error": error,
        }),
    )
}

/// Whether the request proves it comes from osq's own page.
fn proven(headers: &HeaderMap, guard: &Guard, token: &Token) -> bool {
    guard.requires_allowed_origin(headers)
        && json_content_type(headers)
        && token_proof(headers, token)
}

/// Whether there is one JSON content type, ignoring case and parameters.
fn json_content_type(headers: &HeaderMap) -> bool {
    let mut values = headers.get_all(header::CONTENT_TYPE).iter();
    let Some(value) = values.next() else {
        return false;
    };
    if values.next().is_some() {
        return false;
    }
    value.to_str().is_ok_and(|text| {
        text.split(';')
            .next()
            .map_or("", str::trim)
            .eq_ignore_ascii_case("application/json")
    })
}

/// Whether there is one token header equal to the server's token.
fn token_proof(headers: &HeaderMap, token: &Token) -> bool {
    let mut values = headers.get_all(TOKEN_HEADER).iter();
    let Some(value) = values.next() else {
        return false;
    };
    if values.next().is_some() {
        return false;
    }
    value.to_str().is_ok_and(|provided| token.matches(provided))
}

/// Extracts and checks the change selector from the raw request path.
fn selector(uri: &Uri, prefix: &str) -> Option<String> {
    let raw = uri.path().strip_prefix(prefix)?;
    decode_selector(raw)
}

/// Percent-decodes a selector once and refuses every unsafe form.
fn decode_selector(raw: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(raw.len());
    let mut source = raw.bytes();
    while let Some(byte) = source.next() {
        if byte == b'%' {
            let high = hex_digit(source.next()?)?;
            let low = hex_digit(source.next()?)?;
            bytes.push(high * 16 + low);
        } else {
            bytes.push(byte);
        }
    }
    let decoded = String::from_utf8(bytes).ok()?;
    let unsafe_selector = decoded.is_empty()
        || decoded == DOT
        || decoded == DOT_DOT
        || decoded.starts_with('-')
        || decoded.contains('/')
        || decoded.contains('\\')
        || decoded.contains('\0');
    if unsafe_selector { None } else { Some(decoded) }
}

/// The value of one hex digit byte.
fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Parses one tap body into the action it names.
fn parse_action(body: &[u8]) -> Result<Action, &'static str> {
    let value: Value = serde_json::from_slice(body).map_err(|_| "body is not valid JSON")?;
    let Value::Object(members) = value else {
        return Err("body must be a JSON object");
    };
    let verb = members.get("verb").and_then(Value::as_str);
    match verb {
        Some("approve") => approve_action(&members),
        Some("land") => Ok(Action::Land),
        Some("reject") => reject_action(&members),
        Some("retry") => retry_action(&members),
        Some("plan") => plan_action(&members),
        _ => Err("verb must be approve, land, reject, retry, or plan"),
    }
}

/// Checks an `approve` body's optional `opened` list and drops it.
fn approve_action(members: &serde_json::Map<String, Value>) -> Result<Action, &'static str> {
    if let Some(opened) = members.get("opened") {
        let valid = matches!(
            opened,
            Value::Array(items) if items.iter().all(|item| item.as_str().is_some())
        );
        if !valid {
            return Err("approve opened must be a list of strings");
        }
    }
    Ok(Action::Approve)
}

/// Builds `reject` from a non-empty reason.
fn reject_action(members: &serde_json::Map<String, Value>) -> Result<Action, &'static str> {
    let reason = members
        .get("reason")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or("reject requires a non-empty string reason")?;
    Ok(Action::Reject {
        reason: reason.to_owned(),
    })
}

/// Builds `retry` from a non-empty target.
fn retry_action(members: &serde_json::Map<String, Value>) -> Result<Action, &'static str> {
    let target = members
        .get("target")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or("retry requires a non-empty string target")?;
    Ok(Action::Retry {
        target: target.to_owned(),
    })
}

/// Builds `plan` from its optional non-empty notes.
fn plan_action(members: &serde_json::Map<String, Value>) -> Result<Action, &'static str> {
    let notes = match members.get("notes") {
        None => None,
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
        Some(_) => return Err("plan notes must be a non-empty string"),
    };
    Ok(Action::Plan { notes })
}
