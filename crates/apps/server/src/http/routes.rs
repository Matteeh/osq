//! Operation routes mounted from the operations `Dispatch` lists, with a
//! JSON fallback for every other path.

use std::sync::Arc;

use axum::Router;
use axum::extract::RawPathParams;
use axum::http::StatusCode;
use axum::routing::get;
use osq_core::Access;
use serde_json::{Map, Value};

use super::actions::{self, Tap};
use super::commands::{self, Commands};
use super::files::{self, Files};
use super::pages::Pages;
use super::proof::Proof;
use super::writes::{self, Writes};
use super::{Turn, answers, events};
use crate::{Announcer, Dashboard, Dispatch};

/// The paths of the operations that write.
pub(crate) fn writing_paths(dispatch: &Dispatch) -> Vec<String> {
    dispatch
        .operations()
        .into_iter()
        .filter(|operation| operation.access != Access::Read)
        .filter_map(|operation| operation.path)
        .collect()
}

/// Builds the router with one route per operation path, the event streams,
/// the taps, the remote paths and the dashboard fallback.
pub(crate) fn router(
    dispatch: Dispatch,
    announcer: &Announcer,
    tap_proof: &Proof,
    command_proof: &Proof,
    dashboard: Dashboard,
    turns: &[Turn],
) -> Router {
    let projects = dispatch.projects().to_vec();
    let operations = dispatch.operations();
    let server = dispatch.is_server();
    let dispatch = Arc::new(dispatch);
    let mut router = Router::new();
    for (index, project) in projects.iter().enumerate() {
        let stream = events::route(announcer.clone());
        router = router.route(&format!("/p/{}/api/events", project.name), stream.clone());
        if index == 0 {
            router = router.route("/api/events", stream);
        }
        let turn = Arc::clone(&turns[index]);
        let tap = Tap::new(
            Arc::clone(&dispatch),
            tap_proof.clone(),
            Arc::clone(&turn),
            project.name.clone(),
            format!("/p/{}/api/actions/", project.name),
        );
        router = router.route(
            &format!("/p/{}/api/actions/{{change}}", project.name),
            actions::route(tap),
        );
        if index == 0 {
            let bare = Tap::new(
                Arc::clone(&dispatch),
                tap_proof.clone(),
                Arc::clone(&turn),
                project.name.clone(),
                "/api/actions/".to_owned(),
            );
            router = router.route("/api/actions/{change}", actions::route(bare));
        }
        router = mount_server_document(router, &dispatch, project, index == 0);
        if server {
            router = mount_remote(router, &dispatch, command_proof, &turn, project, index == 0);
        }
        for operation in &operations {
            let Some(path) = &operation.path else {
                continue;
            };
            let handler = if operation.access == Access::Read {
                method_router(
                    Arc::clone(&dispatch),
                    project.name.clone(),
                    operation.name.clone(),
                )
            } else {
                writes::route(Writes {
                    dispatch: Arc::clone(&dispatch),
                    proof: tap_proof.clone(),
                    turn: Arc::clone(&turn),
                    project: project.name.clone(),
                    operation: operation.name.clone(),
                })
            };
            let prefixed = format!("/p/{}/api/{path}", project.name);
            router = router.route(&prefixed, handler.clone());
            if index == 0 {
                router = router.route(&format!("/api/{path}"), handler);
            }
        }
    }
    let names = projects
        .iter()
        .map(|project| project.name.clone())
        .collect();
    let pages = Pages::new(dashboard, names);
    router.fallback(move |uri: axum::http::Uri| {
        let pages = pages.clone();
        async move { pages.answer(&uri) }
    })
}

/// Mounts one project's server document path, bare too for the first.
fn mount_server_document(
    mut router: Router,
    dispatch: &Arc<Dispatch>,
    project: &crate::Project,
    bare: bool,
) -> Router {
    let handler = server_document_route(Arc::clone(dispatch), project.name.clone());
    router = router.route(&format!("/p/{}/api/server", project.name), handler.clone());
    if bare {
        router = router.route("/api/server", handler);
    }
    router
}

/// Builds the GET and HEAD handler of a project's server document.
fn server_document_route(dispatch: Arc<Dispatch>, project: String) -> axum::routing::MethodRouter {
    get(move || {
        let dispatch = Arc::clone(&dispatch);
        let project = project.clone();
        async move {
            let document =
                tokio::task::spawn_blocking(move || dispatch.server_document(&project)).await;
            match document {
                Ok(Some(document)) => answers::json(StatusCode::OK, &document),
                _ => answers::not_found(),
            }
        }
    })
}

/// Mounts one project's commands and files paths, bare too for the first.
fn mount_remote(
    mut router: Router,
    dispatch: &Arc<Dispatch>,
    proof: &Proof,
    turn: &Turn,
    project: &crate::Project,
    bare: bool,
) -> Router {
    let prefixed_commands = Commands::new(
        Arc::clone(dispatch),
        proof.clone(),
        Arc::clone(turn),
        project.name.clone(),
    );
    router = router.route(
        &format!("/p/{}/api/commands", project.name),
        commands::route(prefixed_commands),
    );
    let prefixed_files = Files::new(
        Arc::clone(dispatch),
        proof.clone(),
        Arc::clone(turn),
        project.name.clone(),
        format!("/p/{}/api/files/", project.name),
    );
    router = router.route(
        &format!("/p/{}/api/files/{{change}}", project.name),
        files::route(prefixed_files),
    );
    if bare {
        let bare_commands = Commands::new(
            Arc::clone(dispatch),
            proof.clone(),
            Arc::clone(turn),
            project.name.clone(),
        );
        router = router.route("/api/commands", commands::route(bare_commands));
        let bare_files = Files::new(
            Arc::clone(dispatch),
            proof.clone(),
            Arc::clone(turn),
            project.name.clone(),
            "/api/files/".to_owned(),
        );
        router = router.route("/api/files/{change}", files::route(bare_files));
    }
    router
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
