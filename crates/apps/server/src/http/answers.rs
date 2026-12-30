//! JSON answers for every HTTP result and the error status table.

use std::sync::Arc;

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use osq_core::FeatureError;
use serde_json::{Value, json};

use crate::{Caller, Dispatch, DispatchError, Request};

/// Builds a JSON answer on one line with the answer headers, in byte order.
pub(crate) fn json(status: StatusCode, document: &Value) -> Response {
    (
        status,
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        document.to_string(),
    )
        .into_response()
}

/// Answers an error status with `{"error": <message>}`.
pub(crate) fn error(status: StatusCode, message: &str) -> Response {
    json(status, &json!({ "error": message }))
}

/// Answers a refused method with 405 and its `Allow` header.
pub(crate) fn method_not_allowed(write: Option<&str>) -> Response {
    let allow = match write {
        Some("POST") => HeaderValue::from_static("GET, HEAD, POST"),
        Some("PUT") => HeaderValue::from_static("GET, HEAD, PUT"),
        _ => HeaderValue::from_static("GET, HEAD"),
    };
    let mut response = error(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
    response.headers_mut().insert(header::ALLOW, allow);
    response
}

/// Answers every unknown path with 404 JSON.
pub(crate) fn not_found() -> Response {
    error(StatusCode::NOT_FOUND, "not found")
}

/// Runs one operation as a visitor on a blocking thread and answers it as JSON.
pub(crate) async fn call(
    dispatch: Arc<Dispatch>,
    project: String,
    operation: String,
    input: Value,
) -> Response {
    let request = Request {
        caller: Caller::Visitor,
        project,
        operation,
        input,
    };
    let outcome = tokio::task::spawn_blocking(move || dispatch.run(&request)).await;
    match outcome {
        Err(_) => error(StatusCode::INTERNAL_SERVER_ERROR, "the call stopped"),
        Ok(Err(error)) => dispatch_error(&error),
        Ok(Ok(run)) => match run.result {
            Ok(reply) => json(StatusCode::OK, &reply.document),
            Err(error) => feature_error(&error),
        },
    }
}

/// Answers a refusal from the door with the status of its kind.
pub(crate) fn dispatch_error(error: &DispatchError) -> Response {
    let status = match error {
        DispatchError::NotAllowed(_) => StatusCode::FORBIDDEN,
        DispatchError::UnknownProject(_) | DispatchError::UnknownOperation(_) => {
            StatusCode::NOT_FOUND
        }
    };
    self::error(status, &error.to_string())
}

/// Answers a failure from a feature with the status of its kind.
pub(crate) fn feature_error(error: &FeatureError) -> Response {
    let status = match error {
        FeatureError::Usage { .. } => StatusCode::BAD_REQUEST,
        FeatureError::NotFound { .. } | FeatureError::UnknownOperation { .. } => {
            StatusCode::NOT_FOUND
        }
        FeatureError::Conflict { .. } => StatusCode::CONFLICT,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    self::error(status, &error.to_string())
}
