//! The HTTP requests one remote server call makes.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use osq_core::Printed;
use serde_json::{Value, json};
use ureq::http::StatusCode;

use crate::{RemoteError, Server};

/// One blocking client bound to the server it talks to.
pub(crate) struct Client<'a> {
    /// The server the requests address.
    server: &'a Server,
    /// The agent that makes the requests, with status errors off.
    agent: ureq::Agent,
}

impl<'a> Client<'a> {
    /// Builds a client for `server` with no request time limit.
    pub(crate) fn new(server: &'a Server) -> Self {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .build();
        Self {
            server,
            agent: ureq::Agent::new_with_config(config),
        }
    }

    /// Runs one command line on the server and gives what it printed.
    pub(crate) fn command(&self, name: &str, args: &[String]) -> Result<Printed, RemoteError> {
        let token = self.token()?;
        let body = json!({"command": name, "args": args}).to_string();
        let (status, text) = self.write("POST", "commands", &token, &body)?;
        let value = self.success_value(status, &text)?;
        parse_printed(self.server, &value)
    }

    /// Reads every plan file of `folder` from the server.
    pub(crate) fn files(&self, folder: &str) -> Result<BTreeMap<String, String>, RemoteError> {
        let path = format!("files/{}", encode_component(folder));
        let url = self.server.url(&path);
        let result = self.agent.get(&url).call();
        let (status, text) = parts(self.server, result)?;
        let value = self.success_value(status, &text)?;
        parse_files(self.server, folder, &value)
    }

    /// Replaces the server's plan files of `folder` with `files`.
    pub(crate) fn put_files(
        &self,
        folder: &str,
        files: &BTreeMap<String, String>,
    ) -> Result<(), RemoteError> {
        let token = self.token()?;
        let body = json!({"files": files}).to_string();
        let path = format!("files/{}", encode_component(folder));
        let (status, text) = self.write("PUT", &path, &token, &body)?;
        let _ = self.success_value(status, &text)?;
        Ok(())
    }

    /// Reads the commands write token from the server.
    fn token(&self) -> Result<String, RemoteError> {
        let url = self.server.url("commands");
        let result = self.agent.get(&url).call();
        let (status, text) = parts(self.server, result)?;
        let value = self.success_value(status, &text)?;
        value
            .as_object()
            .and_then(|members| members.get("token"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| RemoteError::malformed(self.server))
    }

    /// Sends one proven write and gives its status and body text.
    fn write(
        &self,
        method: &str,
        path: &str,
        token: &str,
        body: &str,
    ) -> Result<(StatusCode, String), RemoteError> {
        let url = self.server.url(path);
        let origin = self.server.origin();
        let builder = if method == "POST" {
            self.agent.post(&url)
        } else {
            self.agent.put(&url)
        };
        let result = builder
            .header("Origin", origin)
            .header("Content-Type", "application/json")
            .header("X-Osq-Token", token)
            .send(body);
        parts(self.server, result)
    }

    /// Turns a server answer into its JSON value or the matching error.
    fn success_value(&self, status: StatusCode, text: &str) -> Result<Value, RemoteError> {
        if !status.is_success() {
            let reason = error_text(text).unwrap_or_else(|| status_reason(status));
            return Err(RemoteError::refused(self.server, status.as_u16(), &reason));
        }
        serde_json::from_str(text).map_err(|_| RemoteError::malformed(self.server))
    }
}

/// Reads one request's status and body, or maps its transport failure.
fn parts(
    server: &Server,
    result: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<(StatusCode, String), RemoteError> {
    let mut response = result.map_err(|error| RemoteError::unreachable(server, error))?;
    let status = response.status();
    let text = response
        .body_mut()
        .with_config()
        .limit(u64::MAX)
        .read_to_string()
        .map_err(|error| RemoteError::unreachable(server, error))?;
    Ok((status, text))
}

/// The error a refusal body carries, or its status's own name.
fn error_text(body: &str) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    value.as_object()?.get("error")?.as_str().map(str::to_owned)
}

/// The status's canonical name, or its number when it has none.
fn status_reason(status: StatusCode) -> String {
    status
        .canonical_reason()
        .map_or_else(|| status.as_u16().to_string(), str::to_owned)
}

/// Reads a command answer document into its printed streams and code.
fn parse_printed(server: &Server, value: &Value) -> Result<Printed, RemoteError> {
    let malformed = || RemoteError::malformed(server);
    let members = value.as_object().ok_or_else(malformed)?;
    let stdout = members
        .get("stdout")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let stderr = members
        .get("stderr")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let code = members
        .get("exitCode")
        .and_then(Value::as_i64)
        .and_then(|number| i32::try_from(number).ok())
        .ok_or_else(malformed)?;
    Ok(Printed {
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        code,
    })
}

/// Reads a files answer document into the folder's files by path.
fn parse_files(
    server: &Server,
    folder: &str,
    value: &Value,
) -> Result<BTreeMap<String, String>, RemoteError> {
    let malformed = || RemoteError::malformed(server);
    let members = value.as_object().ok_or_else(malformed)?;
    let Some(files) = members.get("files") else {
        return Err(RemoteError::no_files(folder));
    };
    if files.is_null() {
        return Err(RemoteError::no_files(folder));
    }
    let entries = files.as_object().ok_or_else(malformed)?;
    if entries.is_empty() {
        return Err(RemoteError::no_files(folder));
    }
    let mut parsed = BTreeMap::new();
    for (path, text) in entries {
        let text = text.as_str().ok_or_else(malformed)?;
        parsed.insert(path.clone(), text.to_owned());
    }
    Ok(parsed)
}

/// Encodes one path segment, keeping only unreserved characters as themselves.
fn encode_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
