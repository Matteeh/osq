//! Proves the HTTP server's concurrency limit, host guard, method guard,
//! operation routes, HEAD answers and JSON error answers over loopback.

mod client;
mod offers;

use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Barrier};
use std::thread;

use osq_server::{Dashboard, Dispatch, HttpServer, HttpSettings, Project};

use client::Response;

/// The project root every HTTP test serves.
const ROOT: &str = "/work/box";

/// The project's name after `/p/`.
const PROJECT: &str = "box";

/// Starts a server on an ephemeral loopback port with the given settings.
fn start(allowed_hosts: &[&str], max_calls: u64) -> (HttpServer, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let dispatch = Dispatch::new(offers::registry, Project::at(ROOT));
    let settings = HttpSettings {
        allowed_hosts: allowed_hosts
            .iter()
            .map(|host| (*host).to_owned())
            .collect(),
        max_calls,
        dashboard: Dashboard::default(),
    };
    let server = HttpServer::start(listener, dispatch, settings).expect("the server starts");
    let address = server.address();
    (server, address)
}

/// Sends a GET with the server's own loopback host.
fn get(address: SocketAddr, path: &str) -> Response {
    let host = format!("127.0.0.1:{}", address.port());
    client::request(address, "GET", path, &[("Host", &host)])
}

/// Asserts the JSON answer headers every response carries.
fn assert_json_headers(response: &Response) {
    assert_eq!(
        response.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    assert_eq!(response.header("cache-control"), Some("no-store"));
    assert!(
        !response
            .headers
            .iter()
            .any(|(name, _)| name.starts_with("access-control-")),
        "no header may allow another origin"
    );
}

/// Sends one raw request with arbitrary header lines, for host edge cases.
fn raw(address: SocketAddr, method: &str, path: &str, headers: &[(&str, &str)]) -> Response {
    client::request(address, method, path, headers)
}

/// Proves six concurrent slow calls run at most two at once and all answer.
///
/// Covers: rust-server/calls-at-once
#[test]
fn calls_at_once() {
    offers::MAX_AT_ONCE.store(0, std::sync::atomic::Ordering::SeqCst);
    let (_server, address) = start(&[], 2);
    let barrier = Arc::new(Barrier::new(6));
    let handles: Vec<_> = (0..6)
        .map(|_| {
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                get(address, "/api/slow")
            })
        })
        .collect();
    for handle in handles {
        let response = handle.join().expect("the client thread ends");
        assert_eq!(response.status, 200);
    }
    assert_eq!(
        offers::MAX_AT_ONCE.load(std::sync::atomic::Ordering::SeqCst),
        2
    );
}

/// Proves the Host table and that a foreign host beats the method check.
///
/// Covers: rust-server/hosts-a-request-may-name
#[test]
fn hosts_a_request_may_name() {
    let (_server, address) = start(&["box.example.ts.net", "box.lan:8443"], 8);
    let port = address.port();
    let own = format!("127.0.0.1:{port}");
    let local = format!("localhost:{port}");
    let other_port = if port == u16::MAX { 1 } else { port + 1 };
    let other = format!("127.0.0.1:{other_port}");
    let suffix = format!("127.0.0.1:{port}.evil.example");
    let rows = [
        (own.as_str(), 200),
        (local.as_str(), 200),
        ("box.example.ts.net", 200),
        ("box.lan:8443", 200),
        ("box.lan", 403),
        ("127.0.0.1", 403),
        (other.as_str(), 403),
        ("evil.example", 403),
        (suffix.as_str(), 403),
    ];
    for (host, status) in rows {
        let response = raw(address, "GET", "/api/echo/hi", &[("Host", host)]);
        assert_eq!(response.status, status, "host {host}");
        if status == 403 {
            assert_eq!(response.body, r#"{"error":"request refused"}"#);
            assert_json_headers(&response);
        }
    }
    let missing = raw(address, "GET", "/api/echo/hi", &[]);
    assert_eq!(missing.status, 403, "no host");
    assert_eq!(missing.body, r#"{"error":"request refused"}"#);

    let doubled = raw(
        address,
        "GET",
        "/api/echo/hi",
        &[("Host", &own), ("Host", "evil.example")],
    );
    assert_eq!(doubled.status, 403, "two hosts");
    assert_eq!(doubled.body, r#"{"error":"request refused"}"#);

    let refused_post = raw(address, "POST", "/api/echo/hi", &[("Host", "evil.example")]);
    assert_eq!(refused_post.status, 403, "foreign host on POST");
    assert_eq!(refused_post.body, r#"{"error":"request refused"}"#);
}

/// Proves every other method gets 405 on known and unknown paths.
///
/// Covers: rust-server/other-methods
#[test]
fn other_methods() {
    let (_server, address) = start(&[], 8);
    let host = format!("127.0.0.1:{}", address.port());
    for method in ["POST", "PUT", "PATCH", "DELETE", "OPTIONS"] {
        for path in ["/api/echo/hi", "/nope"] {
            let response = raw(address, method, path, &[("Host", &host)]);
            assert_eq!(response.status, 405, "{method} {path}");
            assert_eq!(response.body, r#"{"error":"method not allowed"}"#);
            assert_eq!(response.header("allow"), Some("GET, HEAD"));
            assert_json_headers(&response);
        }
    }
}

/// Proves every row of the operation route and fallback table.
///
/// Covers: rust-server/paths-of-an-operation
#[test]
fn paths_of_an_operation() {
    let (_server, address) = start(&[], 8);
    let echo = r#"{"input":{"word":"hi"},"operation":"echo","root":"/work/box"}"#;
    let spaced = r#"{"input":{"word":"a b"},"operation":"echo","root":"/work/box"}"#;
    let not_found = r#"{"error":"not found"}"#;
    let rows = [
        ("/api/echo/hi", 200, echo),
        ("/api/echo/hi?word=no", 200, echo),
        ("/api/echo/a%20b", 200, spaced),
        (&format!("/p/{PROJECT}/api/echo/hi"), 200, echo),
        ("/p/other/api/echo/hi", 404, not_found),
        ("/api/hidden", 404, not_found),
        ("/api/echo", 404, not_found),
        ("/echo/hi", 404, not_found),
        ("/other.js", 404, not_found),
        ("/api/plan", 403, r#"{"error":"not allowed: plan"}"#),
    ];
    for (path, status, body) in rows {
        let response = get(address, path);
        assert_eq!(response.status, status, "{path}");
        assert_eq!(response.body, body, "{path}");
        assert_json_headers(&response);
    }
}

/// Proves HEAD answers carry GET's status and headers and no body.
///
/// Covers: rust-server/head-request
#[test]
fn head_request() {
    let (_server, address) = start(&[], 8);
    for path in ["/api/echo/hi", "/nope"] {
        let host = format!("127.0.0.1:{}", address.port());
        let get_response = raw(address, "GET", path, &[("Host", &host)]);
        let head_response = raw(address, "HEAD", path, &[("Host", &host)]);
        assert_eq!(head_response.status, get_response.status, "{path}");
        assert_eq!(head_response.headers, get_response.headers, "{path}");
        assert!(head_response.body.is_empty(), "{path}");
    }
}

/// Proves every failure status and error text, and that the server keeps going.
///
/// Covers: rust-server/failed-operations
#[test]
fn failed_operations() {
    let (_server, address) = start(&[], 8);
    let rows = [
        (
            "/api/fails/usage",
            400,
            r#"{"error":"usage of usage: needs a word"}"#,
        ),
        (
            "/api/fails/missing",
            404,
            r#"{"error":"no change matches 7"}"#,
        ),
        (
            "/api/fails/conflict",
            409,
            r#"{"error":"two changes match 7"}"#,
        ),
        (
            "/api/fails/failed",
            500,
            r#"{"error":"failed failed: the disk is full"}"#,
        ),
        ("/api/fails/panics", 500, r#"{"error":"the call stopped"}"#),
    ];
    for (path, status, body) in rows {
        let response = get(address, path);
        assert_eq!(response.status, status, "{path}");
        assert_eq!(response.body, body, "{path}");
        assert_json_headers(&response);
    }
    let last = get(address, "/api/echo/hi");
    assert_eq!(last.status, 200);
    assert_eq!(
        last.body,
        r#"{"input":{"word":"hi"},"operation":"echo","root":"/work/box"}"#
    );
}
