//! Reading the `OSQ_SERVER` value into the server it names.

use crate::RemoteError;

/// The osq server named by `OSQ_SERVER`.
///
/// Implements: rust-remote/server-address
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    /// `http` or `https`.
    scheme: String,
    /// The host, with its port when given.
    host: String,
    /// The project name after `/p/`.
    project: String,
}

impl Server {
    /// Reads `OSQ_SERVER`: `None` for a blank value and the server it names
    /// otherwise.
    ///
    /// # Errors
    ///
    /// Returns a [`RemoteError`] when the text is not a project URL, naming
    /// the expected form and the value.
    ///
    /// Implements: rust-remote/server-address
    pub fn read(value: &str) -> Result<Option<Self>, RemoteError> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        parse(trimmed)
            .map(Some)
            .ok_or_else(|| RemoteError::invalid_server(value))
    }

    /// The project URL with its trailing slash, as errors name it.
    pub(crate) fn address(&self) -> String {
        format!("{}://{}/p/{}/", self.scheme, self.host, self.project)
    }

    /// The scheme and host, as the write proof's `Origin` header carries them.
    pub(crate) fn origin(&self) -> String {
        format!("{}://{}", self.scheme, self.host)
    }

    /// The URL of `path` below the project's `api/` prefix.
    pub(crate) fn url(&self, path: &str) -> String {
        format!("{}api/{path}", self.address())
    }

    /// The project's name.
    pub(crate) fn project(&self) -> &str {
        &self.project
    }

    /// The host with each `:` made a `-`, as a working copy folder names it.
    pub(crate) fn host_folder(&self) -> String {
        self.host.replace(':', "-")
    }
}

/// Parses one trimmed server value, giving `None` for anything invalid.
fn parse(value: &str) -> Option<Server> {
    let lower = value.to_ascii_lowercase();
    let (scheme, prefix) = if lower.starts_with("http://") {
        ("http", "http://".len())
    } else if lower.starts_with("https://") {
        ("https", "https://".len())
    } else {
        return None;
    };
    let rest = &value[prefix..];
    let (host, path) = rest.split_once('/')?;
    if !host_is_valid(host) {
        return None;
    }
    let after_p = path.strip_prefix("p/")?;
    let project = after_p.strip_suffix('/').unwrap_or(after_p);
    if !project_is_valid(project) {
        return None;
    }
    Some(Server {
        scheme: scheme.to_owned(),
        host: host.to_owned(),
        project: project.to_owned(),
    })
}

/// Whether `host` is a host with an optional numeric port and no credentials.
fn host_is_valid(host: &str) -> bool {
    if host.is_empty()
        || host.chars().any(|character| {
            character.is_whitespace()
                || character.is_control()
                || matches!(character, '@' | '?' | '#' | '/' | '\\')
        })
    {
        return false;
    }
    match host.rsplit_once(':') {
        None => true,
        Some((name, port)) => {
            !name.is_empty()
                && !name.contains(':')
                && !port.is_empty()
                && port.bytes().all(|byte| byte.is_ascii_digit())
        }
    }
}

/// Whether `project` is one plain name that starts with a letter or digit.
fn project_is_valid(project: &str) -> bool {
    let mut bytes = project.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}
