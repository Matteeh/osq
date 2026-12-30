//! Plan files from another machine: read as a visitor and replace as a
//! planner, waiting for the project's turn to write.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::Response;
use axum::routing::{MethodRouter, get, put};
use serde_json::{Map, Value, json};

use super::proof::Proof;
use super::{Turn, answers, paths};
use crate::{Caller, Dispatch, Request};

/// All that one project's files route needs for each request.
#[derive(Clone)]
pub(crate) struct Files {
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

impl Files {
    /// Builds the files state for one project and one path prefix.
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

/// Builds the GET and PUT routes for one project's files path.
pub(crate) fn route(files: Files) -> MethodRouter {
    let get_files = files.clone();
    let get_handler = get(move |headers: HeaderMap, uri: Uri| {
        let files = get_files.clone();
        async move { answer_get(files, &headers, &uri).await }
    });
    let put_handler = put(move |headers: HeaderMap, uri: Uri, body: Body| {
        let files = files.clone();
        async move { answer_put(files, headers, &uri, body).await }
    });
    get_handler.put(put_handler)
}

/// Answers a GET by reading the change's files as a visitor.
async fn answer_get(files: Files, headers: &HeaderMap, uri: &Uri) -> Response {
    if !files.proof.read_allowed(headers) {
        return answers::error(StatusCode::FORBIDDEN, "request refused");
    }
    let Some(change) = paths::selector(uri, &files.prefix) else {
        return answers::error(StatusCode::BAD_REQUEST, "unsafe change selector");
    };
    answers::call(
        Arc::clone(&files.dispatch),
        files.project,
        "read_files".to_owned(),
        json!({ "change": change }),
    )
    .await
}

/// Answers a PUT by replacing the change's files as a planner after its turn.
async fn answer_put(files: Files, headers: HeaderMap, uri: &Uri, body: Body) -> Response {
    if !files.proof.proven(&headers) {
        return answers::error(StatusCode::FORBIDDEN, "write request refused");
    }
    let Some(change) = paths::selector(uri, &files.prefix) else {
        return answers::error(StatusCode::BAD_REQUEST, "unsafe change selector");
    };
    let Ok(bytes) = to_bytes(body, paths::MAX_BODY_BYTES).await else {
        return answers::error(StatusCode::BAD_REQUEST, "body does not read");
    };
    let input = match parse_files(&bytes, change) {
        Ok(input) => input,
        Err(text) => return answers::error(StatusCode::BAD_REQUEST, text),
    };
    let held = Arc::clone(&files.turn).lock_owned().await;
    let dispatch = Arc::clone(&files.dispatch);
    let project = files.project;
    let outcome = tokio::task::spawn_blocking(move || {
        let _held = held;
        dispatch.run(&Request {
            caller: Caller::Planner,
            project,
            operation: "replace_files".to_owned(),
            input,
        })
    })
    .await;
    match outcome {
        Err(_) => answers::error(StatusCode::INTERNAL_SERVER_ERROR, "the call stopped"),
        Ok(Err(error)) => answers::dispatch_error(&error),
        Ok(Ok(run)) => match run.result {
            Ok(reply) => answers::json(StatusCode::OK, &reply.document),
            Err(error) => answers::feature_error(&error),
        },
    }
}

/// Parses one files body into the `replace_files` input the path gives.
fn parse_files(body: &[u8], change: String) -> Result<Value, &'static str> {
    let value: Value = serde_json::from_slice(body).map_err(|_| "body is not valid JSON")?;
    let Value::Object(members) = value else {
        return Err("body must be a JSON object");
    };
    let mut input = Map::new();
    input.insert("change".to_owned(), Value::String(change));
    if let Some(files) = members.get("files") {
        input.insert("files".to_owned(), files.clone());
    }
    Ok(Value::Object(input))
}
