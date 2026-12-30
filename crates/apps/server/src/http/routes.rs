//! Operation routes mounted from the operations `Dispatch` lists, with a
//! JSON fallback for every other path.

use std::sync::Arc;

use axum::Router;
use axum::extract::RawPathParams;
use axum::routing::get;
use serde_json::{Map, Value};

use super::{answers, events};
use crate::{Announcer, Dispatch};

/// Builds the router with one route per operation path, the event streams and
/// a JSON fallback.
pub(crate) fn router(dispatch: Dispatch, announcer: &Announcer) -> Router {
    let projects = dispatch.projects().to_vec();
    let operations = dispatch.operations();
    let dispatch = Arc::new(dispatch);
    let mut router = Router::new();
    for (index, project) in projects.iter().enumerate() {
        let stream = events::route(announcer.clone());
        router = router.route(&format!("/p/{}/api/events", project.name), stream.clone());
        if index == 0 {
            router = router.route("/api/events", stream);
        }
        for operation in &operations {
            let Some(path) = &operation.path else {
                continue;
            };
            let handler = method_router(
                Arc::clone(&dispatch),
                project.name.clone(),
                operation.name.clone(),
            );
            let prefixed = format!("/p/{}/api/{path}", project.name);
            router = router.route(&prefixed, handler.clone());
            if index == 0 {
                router = router.route(&format!("/api/{path}"), handler);
            }
        }
    }
    router.fallback(|| async { answers::not_found() })
}

/// Builds the GET and HEAD handler that calls one operation of one project.
fn method_router(
    dispatch: Arc<Dispatch>,
    project: String,
    operation: String,
) -> axum::routing::MethodRouter {
    get(move |params: RawPathParams| {
        let dispatch = Arc::clone(&dispatch);
        let project = project.clone();
        let operation = operation.clone();
        async move {
            let input = input(&params);
            answers::call(dispatch, project, operation, input).await
        }
    })
}

/// Turns the decoded path parameters into the operation's JSON input object.
fn input(params: &RawPathParams) -> Value {
    let mut members = Map::new();
    for (name, value) in params {
        members.insert(name.to_owned(), Value::String(value.to_owned()));
    }
    Value::Object(members)
}
