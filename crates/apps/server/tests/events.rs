//! Proves server-sent change events reach every client, reconnect with a full
//! refresh, replace missed events for a slow client, take no call and end
//! when the server stops.

mod client;
mod offers;
mod stream;

use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use osq_server::{Announcer, Dashboard, Dispatch, HttpServer, HttpSettings, Project};
use stream::{Stream, open};

/// The project root every event test serves.
const ROOT: &str = "/work/box";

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

/// Asserts the status and headers of a stream answer.
fn assert_stream_headers(stream: &Stream) {
    assert_eq!(stream.head.status, 200);
    assert_eq!(
        stream.head.header("content-type"),
        Some("text/event-stream; charset=utf-8")
    );
    assert_eq!(stream.head.header("cache-control"), Some("no-store"));
}

/// Proves both event paths stream every announcement to every client.
///
/// Covers: rust-server/events-reach-every-client
#[test]
fn events_reach_every_client() {
    let (server, address) = start(&[], 8);
    let announcer: Announcer = server.announcer();
    let host = format!("127.0.0.1:{}", address.port());
    let mut first = open(address, "/api/events", &[("Host", &host)]);
    let mut second = open(address, "/p/box/api/events", &[("Host", &host)]);
    assert_stream_headers(&first);
    assert_stream_headers(&second);

    announcer.changed(vec![1, 10]);
    announcer.changed(Vec::new());

    for stream in [&mut first, &mut second] {
        assert_eq!(stream.next_event().as_deref(), Some("id: osq"));
        assert_eq!(
            stream.next_event().as_deref(),
            Some("event: changed\ndata: {\"ids\":[1,10]}")
        );
        assert_eq!(
            stream.next_event().as_deref(),
            Some("event: changed\ndata: {\"ids\":[]}")
        );
        assert!(
            stream.quiet(Duration::from_millis(200)),
            "nothing follows the announced events"
        );
    }
}

/// Proves a client that sends `Last-Event-ID` gets a full refresh event.
///
/// Covers: rust-server/a-client-connects-again
#[test]
fn a_client_connects_again() {
    let (server, address) = start(&[], 8);
    let announcer = server.announcer();
    let host = format!("127.0.0.1:{}", address.port());
    let mut stream = open(
        address,
        "/api/events",
        &[("Host", host.as_str()), ("Last-Event-ID", "osq")],
    );
    assert_stream_headers(&stream);

    announcer.changed(vec![3]);

    assert_eq!(
        stream.next_event().as_deref(),
        Some("id: osq\nevent: changed\ndata: {\"ids\":[]}")
    );
    assert_eq!(
        stream.next_event().as_deref(),
        Some("event: changed\ndata: {\"ids\":[3]}")
    );
    assert!(
        stream.quiet(Duration::from_millis(200)),
        "nothing follows the announced event"
    );
}

/// Proves a slow client gets one event without ids before reading 400 events.
///
/// Covers: rust-server/a-client-that-falls-behind
#[test]
fn a_client_that_falls_behind() {
    let (server, address) = start(&[], 8);
    let announcer = server.announcer();
    let host = format!("127.0.0.1:{}", address.port());
    let mut stream = open(address, "/api/events", &[("Host", &host)]);
    assert_eq!(stream.next_event().as_deref(), Some("id: osq"));

    let ids: Vec<u64> = (1..=20_000).collect();
    for _ in 0..400 {
        announcer.changed(ids.clone());
    }

    let mut read = 0;
    let mut missed = false;
    while read < 400 {
        let event = stream.next_event().expect("the stream stays open");
        read += 1;
        if event == "event: changed\ndata: {\"ids\":[]}" {
            missed = true;
            break;
        }
    }
    assert!(missed, "a slow client reads an event without ids");
}

/// Proves open streams take no call and the guard runs before the stream.
///
/// Covers: rust-server/streams-take-no-call
#[test]
fn streams_take_no_call() {
    let (_server, address) = start(&[], 1);
    let host = format!("127.0.0.1:{}", address.port());
    let mut streams: Vec<Stream> = (0..3)
        .map(|_| open(address, "/api/events", &[("Host", &host)]))
        .collect();
    for stream in &mut streams {
        assert_eq!(stream.next_event().as_deref(), Some("id: osq"));
    }

    let operation = client::request(address, "GET", "/api/echo/hi", &[("Host", &host)]);
    assert_eq!(operation.status, 200);

    let head = client::request(address, "HEAD", "/api/events", &[("Host", &host)]);
    assert_eq!(head.status, 200);
    assert_eq!(
        head.header("content-type"),
        Some("text/event-stream; charset=utf-8")
    );
    assert_eq!(head.header("cache-control"), Some("no-store"));
    assert_eq!(head.body, "");

    let post = client::request(address, "POST", "/api/events", &[("Host", &host)]);
    assert_eq!(post.status, 405);

    let evil = client::request(address, "GET", "/api/events", &[("Host", "evil.example")]);
    assert_eq!(evil.status, 403);

    let other = client::request(address, "GET", "/p/other/api/events", &[("Host", &host)]);
    assert_eq!(other.status, 404);
    assert_eq!(other.body, r#"{"error":"not found"}"#);
}

/// Proves dropping the server ends every open stream.
///
/// Covers: rust-server/a-stopped-server-ends-its-streams
#[test]
fn a_stopped_server_ends_its_streams() {
    let (server, address) = start(&[], 8);
    let host = format!("127.0.0.1:{}", address.port());
    let mut stream = open(address, "/api/events", &[("Host", &host)]);
    assert_eq!(stream.next_event().as_deref(), Some("id: osq"));

    drop(server);

    assert_eq!(stream.next_event(), None);
}
