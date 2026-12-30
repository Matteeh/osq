//! The dashboard fallback: exact file lookups and the page served when the
//! program has no dashboard.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Redirect, Response};

use super::answers;
use crate::Dashboard;

/// The self-only policy the dashboard page carries, matching TypeScript's.
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self'; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'none'; frame-ancestors 'none'";
/// The cache control of fingerprinted files below `assets/`.
const IMMUTABLE: &str = "public, max-age=31536000, immutable";
/// The cache control of every other dashboard file.
const NO_CACHE: &str = "no-cache";
/// The HTML page an empty dashboard serves in place of `index.html`.
const WITHOUT_DASHBOARD: &str = "<!doctype html>\n<html lang=\"en\">\n<head><meta charset=\"utf-8\"><title>osq</title></head>\n<body><p>This osq was built without its dashboard. Run <code>pnpm build</code> to build it.</p></body>\n</html>\n";

/// The dashboard and the projects whose `/p/<project>/` paths serve it.
#[derive(Clone)]
pub(crate) struct Pages {
    /// The dashboard's files, shared by every request.
    dashboard: Arc<Dashboard>,
    /// The served project names.
    projects: Vec<String>,
}

impl Pages {
    /// Builds the fallback state for one dashboard and its served projects.
    pub(crate) fn new(dashboard: Dashboard, projects: Vec<String>) -> Self {
        Self {
            dashboard: Arc::new(dashboard),
            projects,
        }
    }

    /// Answers one GET or HEAD that no operation or event route matched.
    pub(crate) fn answer(&self, uri: &Uri) -> Response {
        let path = uri.path();
        for project in &self.projects {
            if path == format!("/p/{project}") {
                return Redirect::permanent(&format!("/p/{project}/")).into_response();
            }
        }
        let file = self.file_path(path);
        if let Some(body) = self.dashboard.file(file) {
            return page(file, body);
        }
        if file == "index.html" {
            return page(file, WITHOUT_DASHBOARD.as_bytes());
        }
        answers::not_found()
    }

    /// Maps a request path to the dashboard file path it names, without decoding.
    fn file_path<'a>(&self, path: &'a str) -> &'a str {
        for project in &self.projects {
            let prefix = format!("/p/{project}/");
            if let Some(rest) = path.strip_prefix(&prefix) {
                return if rest.is_empty() { "index.html" } else { rest };
            }
        }
        let rest = path.strip_prefix('/').unwrap_or(path);
        if rest.is_empty() { "index.html" } else { rest }
    }
}

/// Builds one dashboard file answer with its type, caching and page policy.
fn page(file: &str, body: &[u8]) -> Response {
    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type(file))
        .header(header::CACHE_CONTROL, cache_control(file));
    if is_html(file) {
        builder = builder.header(header::CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY);
    }
    builder
        .body(Body::from(body.to_vec()))
        .unwrap_or_else(|_| answers::not_found())
}

/// The content type of a dashboard file from its extension.
fn content_type(path: &str) -> &'static str {
    match extension(path).as_deref() {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// The lower-case extension of a path's last segment, when it has one.
fn extension(path: &str) -> Option<String> {
    let name = path.rsplit('/').next()?;
    let (_, extension) = name.rsplit_once('.')?;
    Some(extension.to_ascii_lowercase())
}

/// Whether a dashboard file is an HTML page.
fn is_html(path: &str) -> bool {
    extension(path).as_deref() == Some("html")
}

/// The cache control of a dashboard file: immutable below `assets/`, else no-cache.
fn cache_control(file: &str) -> &'static str {
    if file.starts_with("assets/") {
        IMMUTABLE
    } else {
        NO_CACHE
    }
}
