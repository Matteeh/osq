//! A minimal HTTP/1.1 client for the server tests, over a real TCP stream.

use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// How long a test waits for one answer before failing.
const READ_TIMEOUT: Duration = Duration::from_secs(5);

/// One answer read from the server.
pub struct Response {
    /// The status code.
    pub status: u16,
    /// The headers with lower-case names, in the order they arrived.
    pub headers: Vec<(String, String)>,
    /// The body as UTF-8 text.
    pub body: String,
}

impl Response {
    /// The first value of a header with this name, ignoring case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// Sends one request for a method and path with the given header lines and
/// reads the whole answer until the server closes the connection.
pub fn request(
    address: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
) -> Response {
    let mut text = format!("{method} {path} HTTP/1.1\r\n");
    for (name, value) in headers {
        let _ = write!(text, "{name}: {value}\r\n");
    }
    text.push_str("Connection: close\r\n\r\n");
    send(address, &text)
}

/// Writes one raw request, reads to the end and parses the answer.
pub fn send(address: SocketAddr, text: &str) -> Response {
    let mut stream = TcpStream::connect(address).expect("the server accepts connections");
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .expect("the read timeout is set");
    stream
        .write_all(text.as_bytes())
        .expect("the request is written");
    stream.flush().expect("the request is flushed");
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).expect("the answer is read");
    let raw = String::from_utf8(bytes).expect("the answer is UTF-8");
    parse(&raw)
}

/// Splits a raw HTTP answer into its status, headers and body.
fn parse(raw: &str) -> Response {
    let (head, body) = raw
        .split_once("\r\n\r\n")
        .expect("the answer has a head and a body");
    let mut lines = head.split("\r\n");
    let status_line = lines.next().expect("the answer has a status line");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .expect("the status line holds a status")
        .parse()
        .expect("the status is a number");
    let headers = lines
        .map(|line| {
            let (name, value) = line.split_once(':').expect("a header holds a colon");
            (name.to_ascii_lowercase(), value.trim().to_owned())
        })
        .collect();
    Response {
        status,
        headers,
        body: body.to_owned(),
    }
}
