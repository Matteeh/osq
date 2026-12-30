//! Proves the server living through an approval announces events and ignores
//! reads until a change's new worktree is written.

use std::fs;
use std::io::{self, BufRead as _, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command as ProcessCommand, Stdio};
use std::time::{Duration, Instant};

/// The path of the built binary under test.
const BINARY: &str = env!("CARGO_BIN_EXE_osq");

/// How many seconds the `timeout` wrapper gives the server child.
const TIMEOUT_SECONDS: &str = "60";

/// How long one HTTP answer may take before the test fails.
const READ_TIMEOUT: Duration = Duration::from_secs(10);

/// How long a stream must stay quiet after a read or an approval.
const QUIET: Duration = Duration::from_millis(1500);

/// The fixture change the approval runs on.
const FOLDER: &str = "001-alpha-twice";

/// The author the fixture commits carry.
const AUTHOR: &str = "Osq Bot <bot@example.com>";

/// How many bytes one socket read asks for.
const READ_SIZE: usize = 8192;

/// One scratch repository and its private home and worktree folders.
struct Scratch {
    /// The scratch root that holds `repo`, `home` and `worktrees`.
    base: PathBuf,
    /// The git repository under `base/repo`.
    repo: PathBuf,
    /// The private home folder every process uses.
    home: PathBuf,
}

/// One open SSE connection to the server.
struct Stream {
    /// The socket the answer arrives on.
    socket: TcpStream,
    /// Bytes read from the socket but not yet decoded.
    raw: Vec<u8>,
    /// Decoded body bytes not yet given as events.
    body: Vec<u8>,
    /// Whether the body uses chunked transfer encoding.
    chunked: bool,
    /// Whether the stream has ended.
    ended: bool,
}

/// The server child started through `timeout`.
struct ServerProcess {
    /// The `timeout` process that passes a termination on to the server.
    child: Child,
}

impl ServerProcess {
    /// Starts `serve --port 0` under `timeout 60` with its own home.
    fn start(scratch: &Scratch) -> Self {
        let child = ProcessCommand::new("timeout")
            .arg(TIMEOUT_SECONDS)
            .arg(BINARY)
            .args(["serve", "--port", "0"])
            .current_dir(&scratch.repo)
            .env("HOME", &scratch.home)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the server starts");
        Self { child }
    }

    /// Reads the loopback address the server prints on stdout.
    fn address(&mut self) -> SocketAddr {
        let stdout = self.child.stdout.take().expect("stdout is piped");
        let mut reader = io::BufReader::new(stdout);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .expect("the address line is read");
        let trimmed = line.trim();
        let rest = trimmed
            .strip_prefix("http://")
            .expect("the address starts with http://");
        let host = rest
            .strip_suffix('/')
            .expect("the address line ends with /");
        host.parse().expect("the address is a socket address")
    }
}

impl Drop for ServerProcess {
    /// Sends a termination through `kill` to `timeout`, which passes it on.
    fn drop(&mut self) {
        let pid = self.child.id().to_string();
        let _ = ProcessCommand::new("kill")
            .args(["-s", "TERM", &pid])
            .status();
        let _ = self.child.wait();
    }
}

impl Stream {
    /// Opens a GET of `/api/events` with the server's loopback host.
    fn open(address: SocketAddr) -> Self {
        let mut socket = TcpStream::connect(address).expect("the server accepts connections");
        let request = format!(
            "GET /api/events HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n",
            address.port()
        );
        socket
            .write_all(request.as_bytes())
            .expect("the request is written");
        socket.flush().expect("the request is flushed");
        let mut stream = Self {
            socket,
            raw: Vec::new(),
            body: Vec::new(),
            chunked: false,
            ended: false,
        };
        stream.read_head();
        stream
    }

    /// Reads until the answer's head has arrived and parses it.
    fn read_head(&mut self) {
        loop {
            if let Some(boundary) = find(&self.raw, b"\r\n\r\n") {
                let text = String::from_utf8(self.raw[..boundary].to_vec())
                    .expect("the answer head is UTF-8");
                let head = parse_head(&text);
                self.chunked = head
                    .iter()
                    .any(|(name, value)| name == "transfer-encoding" && value.contains("chunked"));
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
    fn next_event(&mut self) -> Option<String> {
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
    fn quiet(&mut self, duration: Duration) -> bool {
        let deadline = Instant::now() + duration;
        loop {
            self.decode();
            if find(&self.body, b"\n\n").is_some() {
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

/// Creates a scratch repository from the `steered-repo` fixture.
fn scratch(name: &str) -> Scratch {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("serve_live")
        .join(name);
    let _ = fs::remove_dir_all(&base);
    let repo = base.join("repo");
    let home = base.join("home");
    fs::create_dir_all(&home).expect("the scratch home is created");
    copy_tree(&fixture(), &repo);
    let scratch = Scratch { base, repo, home };
    git(&scratch, &["init", "-q", "-b", "main"]);
    git(&scratch, &["config", "user.name", "Osq Tester"]);
    git(&scratch, &["config", "user.email", "tester@example.com"]);
    git(&scratch, &["config", "commit.gpgsign", "false"]);
    exclude(&scratch);
    write_config(&scratch);
    git(
        &scratch,
        &["add", "-A", "--", ".", ":!openspec/changes/001-alpha-twice"],
    );
    git(&scratch, &["commit", "-q", "-m", "fixture"]);
    scratch
}

/// Writes the repository's `osq.toml` with git and its worktree root.
fn write_config(scratch: &Scratch) {
    let worktrees = scratch.base.join("worktrees");
    let text = format!(
        "[vcs]\nenabled = true\nauthor = \"{AUTHOR}\"\nworktreeRoot = \"{}\"\n",
        worktrees.display()
    );
    fs::write(scratch.repo.join("osq.toml"), text).expect("osq.toml is written");
}

/// Appends the settings files a repository ignores to `.git/info/exclude`.
fn exclude(scratch: &Scratch) {
    let path = scratch.repo.join(".git/info/exclude");
    let mut text = fs::read_to_string(&path).unwrap_or_default();
    text.push_str("osq.config.mjs\nosq.toml\nnode_modules\n");
    fs::write(path, text).expect("the exclude file is written");
}

/// Runs git in the scratch repo with the scratch home, giving stdout.
fn git(scratch: &Scratch, args: &[&str]) -> String {
    let output = ProcessCommand::new("git")
        .args(args)
        .current_dir(&scratch.repo)
        .env("HOME", &scratch.home)
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("git writes text")
}

/// The crate's `tests/fixtures` folder.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// The `steered-repo` fixture every test starts from.
fn fixture() -> PathBuf {
    fixtures().join("steered-repo")
}

/// Copies a folder tree, dot folders and files included.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the target folder is created");
    for entry in fs::read_dir(from).expect("the source folder is read") {
        let entry = entry.expect("the folder entry is read");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type is read").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the file is copied");
        }
    }
}

/// Sends a GET for `path` with the loopback host and reads the whole answer.
fn get_status(address: SocketAddr, path: &str) -> u16 {
    let mut stream = TcpStream::connect(address).expect("the server accepts the client");
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .expect("the read timeout is set");
    let host = format!("127.0.0.1:{}", address.port());
    let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    stream
        .write_all(request.as_bytes())
        .expect("the request is written");
    stream.flush().expect("the request is flushed");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("the answer is read");
    let head = raw.split_once("\r\n\r\n").expect("the answer has a head").0;
    head.lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|text| text.parse().ok())
        .expect("the status line holds a number")
}

/// Finds `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Takes one complete event's text from `body`.
fn take_event(body: &mut Vec<u8>) -> Option<String> {
    let boundary = find(body, b"\n\n")?;
    let event = String::from_utf8(body[..boundary].to_vec()).expect("an event is UTF-8");
    body.drain(..boundary + 2);
    Some(event)
}

/// Parses an answer's status line and headers.
fn parse_head(text: &str) -> Vec<(String, String)> {
    text.split("\r\n").skip(1).map(parse_header).collect()
}

/// Parses one header line into its lower-case name and trimmed value.
fn parse_header(line: &str) -> (String, String) {
    let (name, value) = line.split_once(':').expect("a header holds a colon");
    (name.to_ascii_lowercase(), value.trim().to_owned())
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

/// Proves reads give no event, an approval gives at least one, and a write in
/// the new worktree gives one with the change's id.
///
/// Covers: rust-server/an-approval-while-serving
#[test]
fn an_approval_while_serving() {
    let scratch = scratch("approval");
    let mut server = ServerProcess::start(&scratch);
    let address = server.address();
    let mut events = Stream::open(address);
    assert_eq!(events.next_event().as_deref(), Some("id: osq"));

    assert_eq!(get_status(address, "/api/inbox"), 200);
    assert!(
        events.quiet(QUIET),
        "reading the inbox gives no event within 1.5 seconds"
    );

    let output = ProcessCommand::new(BINARY)
        .args(["approve", "1"])
        .current_dir(&scratch.repo)
        .env("HOME", &scratch.home)
        .output()
        .expect("approve runs");
    assert!(
        output.status.success(),
        "approve failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let mut announcements = 0;
    while !events.quiet(QUIET) {
        let event = events.next_event().expect("the stream stays open");
        assert!(
            event.starts_with("event: changed\ndata: "),
            "unexpected event {event:?}"
        );
        announcements += 1;
    }
    assert!(announcements >= 1, "the approval gives at least one event");

    let change = scratch
        .base
        .join("worktrees/repo")
        .join(FOLDER)
        .join("openspec/changes")
        .join(FOLDER);
    fs::write(change.join("tasks/1.md"), "Written while serving.\n")
        .expect("the worktree task file is written");
    assert_eq!(
        events.next_event().as_deref(),
        Some("event: changed\ndata: {\"ids\":[1]}")
    );
    drop(server);
}
