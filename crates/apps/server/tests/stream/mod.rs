//! A streaming HTTP/1.1 text client for the open server-sent event tests.

use std::fmt::Write as _;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};

/// How long one read waits before a test fails.
const READ_TIMEOUT: Duration = Duration::from_secs(5);

/// How many bytes one socket read asks for.
const READ_SIZE: usize = 8192;

/// The head of a streamed answer: its status and headers.
pub struct Head {
    /// The status code.
    pub status: u16,
    /// The headers with lower-case names, in the order they arrived.
    pub headers: Vec<(String, String)>,
}

impl Head {
    /// The first value of a header with this name, ignoring case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// One open HTTP answer whose body stays open as server-sent events.
pub struct Stream {
    /// The socket the answer arrives on.
    socket: TcpStream,
    /// The answer's status and headers.
    pub head: Head,
    /// Bytes read from the socket but not yet decoded.
    raw: Vec<u8>,
    /// Decoded body bytes not yet given as events.
    body: Vec<u8>,
    /// Whether the body uses chunked transfer encoding.
    chunked: bool,
    /// Whether the stream has ended.
    ended: bool,
}

/// Opens a GET of `path` with the given extra header lines and reads its head.
pub fn open(address: SocketAddr, path: &str, headers: &[(&str, &str)]) -> Stream {
    let mut socket = TcpStream::connect(address).expect("the server accepts connections");
    let mut request = format!("GET {path} HTTP/1.1\r\n");
    for (name, value) in headers {
        let _ = write!(request, "{name}: {value}\r\n");
    }
    request.push_str("\r\n");
    socket
        .write_all(request.as_bytes())
        .expect("the request is written");
    socket.flush().expect("the request is flushed");
    let mut stream = Stream {
        socket,
        head: Head {
            status: 0,
            headers: Vec::new(),
        },
        raw: Vec::new(),
        body: Vec::new(),
        chunked: false,
        ended: false,
    };
    stream.read_head();
    stream
}

impl Stream {
    /// Reads until the answer's head has arrived and parses it.
    fn read_head(&mut self) {
        loop {
            if let Some(boundary) = find(&self.raw, b"\r\n\r\n") {
                let text = String::from_utf8(self.raw[..boundary].to_vec())
                    .expect("the answer head is UTF-8");
                let head = parse_head(&text);
                self.chunked = head
                    .header("transfer-encoding")
                    .is_some_and(|value| value.to_ascii_lowercase().contains("chunked"));
                self.head = head;
                self.raw.drain(..boundary + 4);
                return;
            }
            let count = self
                .read_more(READ_TIMEOUT)
                .expect("the answer head is read");
            assert!(count > 0, "the answer has a head");
        }
    }

    /// Gives the next server-sent event as text, or none at the end.
    pub fn next_event(&mut self) -> Option<String> {
        loop {
            self.decode();
            if let Some(event) = take_event(&mut self.body) {
                return Some(event);
            }
            if self.ended {
                return None;
            }
            let count = match self.read_more(READ_TIMEOUT) {
                Ok(count) => count,
                Err(error) if is_timeout(&error) => {
                    panic!("no event arrived within the read time limit");
                }
                Err(error) if is_closed(&error) => 0,
                Err(error) => panic!("the stream read failed: {error}"),
            };
            if count == 0 {
                self.ended = true;
            }
        }
    }

    /// Says whether no event arrives within `duration`.
    pub fn quiet(&mut self, duration: Duration) -> bool {
        let deadline = Instant::now() + duration;
        loop {
            self.decode();
            if event_boundary(&self.body).is_some() {
                return false;
            }
            if self.ended {
                return true;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return true;
            }
            let count = match self.read_more(remaining) {
                Ok(count) => count,
                Err(error) if is_timeout(&error) => return true,
                Err(error) if is_closed(&error) => 0,
                Err(error) => panic!("the stream read failed: {error}"),
            };
            if count == 0 {
                self.ended = true;
            }
        }
    }

    /// Reads more bytes into `raw`, waiting at most `timeout`.
    fn read_more(&mut self, timeout: Duration) -> io::Result<usize> {
        self.socket.set_read_timeout(Some(timeout))?;
        let mut buffer = [0_u8; READ_SIZE];
        let count = self.socket.read(&mut buffer)?;
        self.raw.extend_from_slice(&buffer[..count]);
        Ok(count)
    }

    /// Decodes complete chunk or body bytes from `raw` into `body`.
    fn decode(&mut self) {
        if !self.chunked {
            self.body.append(&mut self.raw);
            return;
        }
        while let Some(line_end) = find(&self.raw, b"\r\n") {
            let line =
                std::str::from_utf8(&self.raw[..line_end]).expect("a chunk size line is UTF-8");
            let size_text = line.split(';').next().unwrap_or(line).trim();
            let size = usize::from_str_radix(size_text, 16).expect("a chunk size is hexadecimal");
            if size == 0 {
                self.ended = true;
                self.raw.clear();
                return;
            }
            let start = line_end + 2;
            let end = start + size;
            if self.raw.len() < end + 2 {
                return;
            }
            self.body.extend_from_slice(&self.raw[start..end]);
            self.raw.drain(..end + 2);
        }
    }
}

/// Finds `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Gives the index where the next event's blank line begins.
fn event_boundary(body: &[u8]) -> Option<usize> {
    find(body, b"\n\n")
}

/// Takes one complete event's text from `body`.
fn take_event(body: &mut Vec<u8>) -> Option<String> {
    let boundary = event_boundary(body)?;
    let event = String::from_utf8(body[..boundary].to_vec()).expect("an event is UTF-8");
    body.drain(..boundary + 2);
    Some(event)
}

/// Parses an answer's status line and headers.
fn parse_head(text: &str) -> Head {
    let mut lines = text.split("\r\n");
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
    Head { status, headers }
}

/// True when a read ended because its time ran out.
fn is_timeout(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

/// True when a read ended because the server closed the connection.
fn is_closed(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe | io::ErrorKind::UnexpectedEof
    )
}
