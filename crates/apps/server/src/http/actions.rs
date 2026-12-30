//! Taps over HTTP: tap bodies, the change selector and the project's turn.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::Response;
use axum::routing::{MethodRouter, get, post};
use serde_json::{Value, json};

use super::proof::Proof;
use super::{Turn, answers, paths};
use crate::{Action, ActionResult, Caller, Dispatch, Request};

/// All that one project's actions route needs for each request.
#[derive(Clone)]
pub(crate) struct Tap {
    /// The door to the features.
    dispatch: Arc<Dispatch>,
    /// The proof for this path's token.
    proof: Proof,
    /// The project's one-at-a-time turn to write.
    turn: Turn,
    /// The served project name.
    project: String,
    /// The raw path before the change selector.
    prefix: String,
}

impl Tap {
    /// Builds the action state for one project and one path prefix.
    pub(crate) fn new(
        dispatch: Arc<Dispatch>,
        proof: Proof,
        turn: Turn,
        project: String,
        prefix: String,
    ) -> Self {
        Self {
            dispatch,
            proof,
            turn,
            project,
            prefix,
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
    if !tap.proof.read_allowed(headers) {
        return answers::error(StatusCode::FORBIDDEN, "request refused");
    }
    let Some(change) = paths::selector(uri, &tap.prefix) else {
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
            Ok(reply) => token_document(reply.document, tap.proof.token_hex()),
        },
    }
}

/// Adds the write token as a member of the actions document.
fn token_document(document: Value, token: &str) -> Response {
    match document {
        Value::Object(mut members) => {
            members.insert("token".to_owned(), Value::String(token.to_owned()));
            answers::json(StatusCode::OK, &Value::Object(members))
        }
        other => answers::json(StatusCode::OK, &other),
    }
}

/// Answers a POST tap, in the order "Taps over HTTP" gives.
async fn answer_post(tap: Tap, headers: HeaderMap, uri: &Uri, body: Body) -> Response {
    if !tap.proof.proven(&headers) {
        return answers::error(StatusCode::FORBIDDEN, "write request refused");
    }
    let Some(change) = paths::selector(uri, &tap.prefix) else {
        return answers::error(StatusCode::BAD_REQUEST, "unsafe change selector");
    };
    let Ok(held) = Arc::clone(&tap.turn).try_lock_owned() else {
        return answers::error(StatusCode::CONFLICT, "another action is running");
    };
    let Ok(bytes) = to_bytes(body, paths::MAX_BODY_BYTES).await else {
        return answers::error(StatusCode::BAD_REQUEST, "body does not read");
    };
    let action = match parse_action(&bytes) {
        Ok(action) => action,
        Err(text) => return answers::error(StatusCode::BAD_REQUEST, text),
    };
    let dispatch = Arc::clone(&tap.dispatch);
    let project = tap.project;
    let outcome = tokio::task::spawn_blocking(move || {
        let _held = held;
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
