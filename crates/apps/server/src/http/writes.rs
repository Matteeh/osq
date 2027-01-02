//! Operations that write, over HTTP: the write token, the proof, the JSON
//! body as the input and the project's turn.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::extract::RawPathParams;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{MethodRouter, get, post};
use serde_json::{Map, Value, json};

use super::proof::Proof;
use super::{Turn, answers, paths};
use crate::{Caller, Dispatch, Request};

/// All that one writing operation's route needs for each request.
#[derive(Clone)]
pub(crate) struct Writes {
    /// The door to the features.
    pub(crate) dispatch: Arc<Dispatch>,
    /// The proof with the tap token.
    pub(crate) proof: Proof,
    /// The project's one-at-a-time turn to write.
    pub(crate) turn: Turn,
    /// The served project name.
    pub(crate) project: String,
    /// The operation's name.
    pub(crate) operation: String,
}

/// Builds the GET and POST routes for one writing operation's path.
pub(crate) fn route(writes: Writes) -> MethodRouter {
    let proof = writes.proof.clone();
    let get_handler = get(move |headers: HeaderMap| {
        let proof = proof.clone();
        async move { answer_get(&proof, &headers) }
    });
    let post_handler = post(
        move |params: RawPathParams, headers: HeaderMap, body: Body| {
            let writes = writes.clone();
            async move { answer_post(writes, &params, &headers, body).await }
        },
    );
    get_handler.post(post_handler)
}

/// Answers a GET with the write token, for osq's own page only.
fn answer_get(proof: &Proof, headers: &HeaderMap) -> Response {
    if !proof.read_allowed(headers) {
        return answers::error(StatusCode::FORBIDDEN, "request refused");
    }
    answers::json(StatusCode::OK, &json!({ "token": proof.token_hex() }))
}

/// Answers a POST by running the operation as a person after its turn.
async fn answer_post(
    writes: Writes,
    params: &RawPathParams,
    headers: &HeaderMap,
    body: Body,
) -> Response {
    if !writes.proof.proven(headers) {
        return answers::error(StatusCode::FORBIDDEN, "write request refused");
    }
    let Ok(bytes) = to_bytes(body, paths::MAX_BODY_BYTES).await else {
        return answers::error(StatusCode::BAD_REQUEST, "body does not read");
    };
    let mut input: Map<String, Value> = match serde_json::from_slice(&bytes) {
        Ok(Value::Object(members)) => members,
        Ok(_) => return answers::error(StatusCode::BAD_REQUEST, "body must be a JSON object"),
        Err(_) => return answers::error(StatusCode::BAD_REQUEST, "body is not valid JSON"),
    };
    for (name, value) in params {
        input.insert(name.to_owned(), Value::String(value.to_owned()));
    }
    let request = Request {
        caller: Caller::Person,
        project: writes.project,
        operation: writes.operation,
        input: Value::Object(input),
    };
    answers::write(writes.dispatch, request, &writes.turn).await
}
