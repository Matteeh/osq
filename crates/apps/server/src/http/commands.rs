//! Commands sent from another machine: the second write token, the body
//! parser and the one turn a non-read command waits for.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{MethodRouter, get, post};
use serde_json::{Value, json};

use super::proof::Proof;
use super::{Turn, answers, paths};
use crate::{Caller, CommandLine, Dispatch};

/// All that one project's commands route needs for each request.
#[derive(Clone)]
pub(crate) struct Commands {
    /// The door to the features.
    dispatch: Arc<Dispatch>,
    /// The proof for this path's token.
    proof: Proof,
    /// The project's one-at-a-time turn to write.
    turn: Turn,
    /// The served project name.
    project: String,
}

impl Commands {
    /// Builds the commands state for one project.
    pub(crate) fn new(dispatch: Arc<Dispatch>, proof: Proof, turn: Turn, project: String) -> Self {
        Self {
            dispatch,
            proof,
            turn,
            project,
        }
    }
}

/// Builds the GET and POST routes for one project's commands path.
pub(crate) fn route(commands: Commands) -> MethodRouter {
    let get_commands = commands.clone();
    let get_handler = get(move |headers: HeaderMap| {
        let commands = get_commands.clone();
        async move { answer_get(&commands, &headers) }
    });
    let post_handler = post(move |headers: HeaderMap, body: Body| {
        let commands = commands.clone();
        async move { answer_post(commands, headers, body).await }
    });
    get_handler.post(post_handler)
}

/// Answers a GET with this path's write token.
fn answer_get(commands: &Commands, headers: &HeaderMap) -> Response {
    if !commands.proof.read_allowed(headers) {
        return answers::error(StatusCode::FORBIDDEN, "request refused");
    }
    answers::json(
        StatusCode::OK,
        &json!({ "token": commands.proof.token_hex() }),
    )
}

/// Answers a POST by running one forwarded command after the write proof.
async fn answer_post(commands: Commands, headers: HeaderMap, body: Body) -> Response {
    if !commands.proof.proven(&headers) {
        return answers::error(StatusCode::FORBIDDEN, "write request refused");
    }
    let Ok(bytes) = to_bytes(body, paths::MAX_BODY_BYTES).await else {
        return answers::error(StatusCode::BAD_REQUEST, "body does not read");
    };
    let line = match parse_command(&bytes) {
        Ok(line) => line,
        Err(text) => return answers::error(StatusCode::BAD_REQUEST, text),
    };
    let turn = if commands.dispatch.only_reads(&line) {
        None
    } else {
        Some(Arc::clone(&commands.turn).lock_owned().await)
    };
    let dispatch = Arc::clone(&commands.dispatch);
    let project = commands.project;
    let outcome = tokio::task::spawn_blocking(move || {
        let _held = turn;
        dispatch.forward(Caller::Person, &project, &line)
    })
    .await;
    match outcome {
        Err(_) => answers::error(StatusCode::INTERNAL_SERVER_ERROR, "the call stopped"),
        Ok(Err(error)) => answers::dispatch_error(&error),
        Ok(Ok(printed)) => answers::json(
            StatusCode::OK,
            &json!({
                "stdout": printed.stdout,
                "stderr": printed.stderr,
                "exitCode": printed.code,
            }),
        ),
    }
}

/// Parses one commands body into the command line it names.
fn parse_command(body: &[u8]) -> Result<CommandLine, &'static str> {
    let value: Value = serde_json::from_slice(body).map_err(|_| "body is not valid JSON")?;
    let Value::Object(members) = value else {
        return Err("body must be a JSON object");
    };
    let command = members.get("command").and_then(Value::as_str);
    let args = members
        .get("args")
        .and_then(Value::as_array)
        .and_then(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
        });
    match (command, args) {
        (Some(command), Some(args)) => Ok(CommandLine::new(command, args)),
        _ => Err("body must be {\"command\": \"<name>\", \"args\": [\"<text>\"]}"),
    }
}
