//! The guard around every route: the Host header first, then the method.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;

use super::answers;

/// The guard settings: the server's port, extra allowed hosts and projects.
#[derive(Clone, Debug)]
pub(crate) struct Guard {
    /// The port the server listens on.
    port: u16,
    /// Host names besides loopback the request may name.
    allowed_hosts: Vec<String>,
    /// The served project names, for recognizing a tap path.
    projects: Vec<String>,
    /// Whether the server runs commands for other machines.
    commands: bool,
    /// The paths of the operations that write, as the operations give them.
    writes: Vec<String>,
}

impl Guard {
    /// Builds the guard for a bound port, configured hosts and served projects.
    pub(crate) fn new(
        port: u16,
        allowed_hosts: Vec<String>,
        projects: Vec<String>,
        commands: bool,
        writes: Vec<String>,
    ) -> Self {
        Self {
            port,
            allowed_hosts,
            projects,
            commands,
            writes,
        }
    }

    /// Whether one host value is loopback for this port or configured.
    fn host_allowed(&self, host: &str) -> bool {
        host == format!("127.0.0.1:{}", self.port)
            || host == format!("localhost:{}", self.port)
            || self.allowed_hosts.iter().any(|allowed| allowed == host)
    }

    /// Whether the headers name an allowed host exactly once.
    fn allows(&self, headers: &HeaderMap) -> bool {
        let mut values = headers.get_all(header::HOST).iter();
        let Some(value) = values.next() else {
            return false;
        };
        if values.next().is_some() {
            return false;
        }
        let Ok(host) = value.to_str() else {
            return false;
        };
        self.host_allowed(host)
    }

    /// Whether an origin is `http://` or `https://` and an allowed host.
    pub(crate) fn origin_allowed(&self, origin: &str) -> bool {
        origin
            .strip_prefix("http://")
            .or_else(|| origin.strip_prefix("https://"))
            .is_some_and(|host| self.host_allowed(host))
    }

    /// Whether there is exactly one Origin header and it is allowed.
    pub(crate) fn requires_allowed_origin(&self, headers: &HeaderMap) -> bool {
        let mut values = headers.get_all(header::ORIGIN).iter();
        let Some(value) = values.next() else {
            return false;
        };
        if values.next().is_some() {
            return false;
        }
        value
            .to_str()
            .is_ok_and(|origin| self.origin_allowed(origin))
    }

    /// Whether the Origin header is absent or names one allowed origin.
    pub(crate) fn optional_origin_allowed(&self, headers: &HeaderMap) -> bool {
        let mut values = headers.get_all(header::ORIGIN).iter();
        match values.next() {
            None => true,
            Some(value) => {
                values.next().is_none()
                    && value
                        .to_str()
                        .is_ok_and(|origin| self.origin_allowed(origin))
            }
        }
    }

    /// Whether a path has exactly one change selector below a base path.
    fn one_segment(path: &str, base: &str) -> bool {
        path.strip_prefix(base)
            .is_some_and(|change| !change.is_empty() && !change.contains('/'))
    }

    /// Whether the path is one of the tap paths "Taps over HTTP" names.
    fn tap_path(&self, path: &str) -> bool {
        Self::one_segment(path, "/api/actions/")
            || self
                .projects
                .iter()
                .any(|project| Self::one_segment(path, &format!("/p/{project}/api/actions/")))
    }

    /// Whether the path is one of the commands paths.
    fn commands_path(&self, path: &str) -> bool {
        path == "/api/commands"
            || self
                .projects
                .iter()
                .any(|project| path == format!("/p/{project}/api/commands"))
    }

    /// Whether the path is one of the plan files paths.
    fn files_path(&self, path: &str) -> bool {
        Self::one_segment(path, "/api/files/")
            || self
                .projects
                .iter()
                .any(|project| Self::one_segment(path, &format!("/p/{project}/api/files/")))
    }

    /// Whether the path is one of a writing operation.
    fn writing_path(&self, path: &str) -> bool {
        let bare = path.strip_prefix("/api/").or_else(|| {
            self.projects
                .iter()
                .find_map(|project| path.strip_prefix(&format!("/p/{project}/api/")))
        });
        bare.is_some_and(|bare| self.writes.iter().any(|write| follows(bare, write)))
    }

    /// The method a write path takes, if this path is one.
    fn write_method(&self, path: &str) -> Option<&'static str> {
        if self.tap_path(path)
            || self.writing_path(path)
            || self.commands && self.commands_path(path)
        {
            return Some("POST");
        }
        if self.commands && self.files_path(path) {
            return Some("PUT");
        }
        None
    }
}

/// Whether a path has the segments of an operation's path, where a segment in
/// braces stands for any text.
fn follows(path: &str, pattern: &str) -> bool {
    let given: Vec<&str> = path.split('/').collect();
    let wanted: Vec<&str> = pattern.split('/').collect();
    given.len() == wanted.len()
        && given
            .iter()
            .zip(wanted)
            .all(|(given, wanted)| wanted.starts_with('{') || *given == wanted)
}

/// Refuses a foreign Host or another method before any route runs.
pub(crate) async fn check(State(guard): State<Guard>, request: Request, next: Next) -> Response {
    if !guard.allows(request.headers()) {
        return answers::error(StatusCode::FORBIDDEN, "request refused");
    }
    let path = request.uri().path();
    let write = guard.write_method(path);
    let method = request.method();
    let read = method == Method::GET || method == Method::HEAD;
    let allowed = read
        || match write {
            Some("POST") => method == Method::POST,
            Some("PUT") => method == Method::PUT,
            _ => false,
        };
    if !allowed {
        return answers::method_not_allowed(write);
    }
    next.run(request).await
}
