//! The guard around every route: the Host header first, then the method.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;

use super::answers;

/// The guard settings: the server's port and the extra allowed hosts.
#[derive(Clone, Debug)]
pub(crate) struct Guard {
    /// The port the server listens on.
    port: u16,
    /// Host names besides loopback the request may name.
    allowed_hosts: Vec<String>,
}

impl Guard {
    /// Builds the guard for a bound port and configured hosts.
    pub(crate) fn new(port: u16, allowed_hosts: Vec<String>) -> Self {
        Self {
            port,
            allowed_hosts,
        }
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
        host == format!("127.0.0.1:{}", self.port)
            || host == format!("localhost:{}", self.port)
            || self.allowed_hosts.iter().any(|allowed| allowed == host)
    }
}

/// Refuses a foreign Host or another method before any route runs.
pub(crate) async fn check(State(guard): State<Guard>, request: Request, next: Next) -> Response {
    if !guard.allows(request.headers()) {
        return answers::error(StatusCode::FORBIDDEN, "request refused");
    }
    if request.method() != Method::GET && request.method() != Method::HEAD {
        return answers::method_not_allowed();
    }
    next.run(request).await
}
