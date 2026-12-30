//! Proves the dashboard's files, their paths and headers, and the page a
//! program without its dashboard serves, all over loopback.

mod client;
mod offers;

use std::net::{SocketAddr, TcpListener};

use osq_server::{Dashboard, Dispatch, HttpServer, HttpSettings, Project};

use client::Response;

/// The project root every dashboard test serves.
const ROOT: &str = "/work/box";

/// The self-only policy the page carries.
const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self'; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'none'; frame-ancestors 'none'";

/// The mutable cache control below `assets/`.
const IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// The HTML of the test dashboard's index.
const INDEX: &str = "<!doctype html><title>osq</title>";

/// Builds the dashboard of files the page scenarios serve.
fn dashboard() -> Dashboard {
    Dashboard::of([
        ("index.html", INDEX),
        ("assets/index-JvbK_tRa.js", "console.log(1);"),
        ("assets/index-DOedYDo3.css", "body{margin:0}"),
        ("assets/plex-CDDApCn2.woff2", "woff2-data"),
        ("assets/other.bin", "other-data"),
        ("licenses/plex-OFL.txt", "license text"),
        ("icon.svg", "<svg></svg>"),
        ("icon.png", "png-data"),
        ("noextension", "plain file"),
        ("data.json", "{}"),
        ("app.js.map", "{}"),
        ("photo.jpg", "jpeg-data"),
        ("photo.jpeg", "jpeg-data"),
        ("anim.gif", "gif-data"),
        ("pic.webp", "webp-data"),
        ("pic.avif", "avif-data"),
        ("favicon.ico", "ico-data"),
        ("font.woff", "woff-data"),
    ])
}

/// Starts a server on an ephemeral loopback port with the given dashboard.
fn start(dashboard: Dashboard) -> (HttpServer, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let dispatch = Dispatch::new(offers::registry, Project::at(ROOT));
    let settings = HttpSettings {
        allowed_hosts: Vec::new(),
        max_calls: 8,
        dashboard,
    };
    let server = HttpServer::start(listener, dispatch, settings).expect("the server starts");
    let address = server.address();
    (server, address)
}

/// Sends a request with the server's own loopback host.
fn request(address: SocketAddr, method: &str, path: &str) -> Response {
    let host = format!("127.0.0.1:{}", address.port());
    client::request(address, method, path, &[("Host", &host)])
}

/// Asserts one dashboard file answer's body, type, caching and policy.
fn assert_file(response: &Response, path: &str, body: &str, content_type: &str, cache: &str) {
    assert_eq!(response.status, 200, "{path}");
    assert_eq!(response.body, body, "{path}");
    assert_eq!(
        response.header("content-type"),
        Some(content_type),
        "{path}"
    );
    assert_eq!(response.header("cache-control"), Some(cache), "{path}");
    let policy = response.header("content-security-policy");
    if content_type.starts_with("text/html") {
        assert_eq!(policy, Some(CSP), "{path}");
    } else {
        assert_eq!(policy, None, "{path}");
    }
    assert!(
        !response
            .headers
            .iter()
            .any(|(name, _)| name.starts_with("access-control-")),
        "{path}: no header may allow another origin"
    );
}

/// Proves `Dashboard::of` compares by both paths and bytes against the default.
///
/// Covers: rust-server/a-dashboard-of-given-files
#[test]
fn a_dashboard_of_given_files() {
    let empty: [(&str, &str); 0] = [];
    assert_eq!(Dashboard::of(empty), Dashboard::default());
    let files = [("index.html", "<h1>one</h1>")];
    let one = Dashboard::of(files);
    assert_ne!(one, Dashboard::default());
    assert_eq!(Dashboard::of(files), one);
    assert_ne!(Dashboard::of([("index.html", "<h1>two</h1>")]), one);
    assert_ne!(Dashboard::of([("other.html", "<h1>one</h1>")]), one);
}

/// Proves the content types of the dashboard extensions outside the table.
fn assert_other_content_types(address: SocketAddr) {
    let rows = [
        ("/data.json", "application/json; charset=utf-8"),
        ("/app.js.map", "application/json; charset=utf-8"),
        ("/photo.jpg", "image/jpeg"),
        ("/photo.jpeg", "image/jpeg"),
        ("/anim.gif", "image/gif"),
        ("/pic.webp", "image/webp"),
        ("/pic.avif", "image/avif"),
        ("/favicon.ico", "image/x-icon"),
        ("/font.woff", "font/woff"),
    ];
    for (path, content_type) in rows {
        let response = request(address, "GET", path);
        assert_eq!(response.status, 200, "{path}");
        assert_eq!(
            response.header("content-type"),
            Some(content_type),
            "{path}"
        );
        assert_eq!(response.header("cache-control"), Some("no-cache"), "{path}");
    }
}

/// Proves every row of the dashboard file table and the HEAD font file.
///
/// Covers: rust-server/files-of-the-dashboard
#[test]
fn files_of_the_dashboard() {
    let (_server, address) = start(dashboard());
    let rows = [
        ("/", INDEX, "text/html; charset=utf-8", "no-cache"),
        ("/index.html", INDEX, "text/html; charset=utf-8", "no-cache"),
        ("/p/box/", INDEX, "text/html; charset=utf-8", "no-cache"),
        ("/?x=1", INDEX, "text/html; charset=utf-8", "no-cache"),
        (
            "/assets/index-JvbK_tRa.js",
            "console.log(1);",
            "text/javascript; charset=utf-8",
            IMMUTABLE,
        ),
        (
            "/p/box/assets/index-JvbK_tRa.js",
            "console.log(1);",
            "text/javascript; charset=utf-8",
            IMMUTABLE,
        ),
        (
            "/assets/index-DOedYDo3.css",
            "body{margin:0}",
            "text/css; charset=utf-8",
            IMMUTABLE,
        ),
        (
            "/licenses/plex-OFL.txt",
            "license text",
            "text/plain; charset=utf-8",
            "no-cache",
        ),
        ("/icon.svg", "<svg></svg>", "image/svg+xml", "no-cache"),
        ("/icon.png", "png-data", "image/png", "no-cache"),
        (
            "/assets/other.bin",
            "other-data",
            "application/octet-stream",
            IMMUTABLE,
        ),
        (
            "/noextension",
            "plain file",
            "application/octet-stream",
            "no-cache",
        ),
    ];
    for (path, body, content_type, cache) in rows {
        let response = request(address, "GET", path);
        assert_file(&response, path, body, content_type, cache);
    }
    assert_other_content_types(address);
    let head = request(address, "HEAD", "/assets/plex-CDDApCn2.woff2");
    assert_eq!(head.status, 200);
    assert_eq!(head.header("content-type"), Some("font/woff2"));
    assert_eq!(head.header("cache-control"), Some(IMMUTABLE));
    assert_eq!(head.header("content-security-policy"), None);
    assert_eq!(head.header("content-length"), Some("10"));
    assert_eq!(head.body, "");
}

/// Proves the paths beside the dashboard and the redirect to its folder.
///
/// Covers: rust-server/paths-beside-the-dashboard
#[test]
fn paths_beside_the_dashboard() {
    let (_server, address) = start(dashboard());
    let missing = r#"{"error":"not found"}"#;
    for path in [
        "/assets",
        "/assets/",
        "/api",
        "/api/nope",
        "/nope.js",
        "/../index.html",
        "/%2E%2E/index.html",
        "/index%2Ehtml",
        "/p/",
        "/p/other/",
        "/p/other/index.html",
    ] {
        let response = request(address, "GET", path);
        assert_eq!(response.status, 404, "{path}");
        assert_eq!(response.body, missing, "{path}");
        assert_eq!(
            response.header("content-type"),
            Some("application/json; charset=utf-8"),
            "{path}"
        );
    }
    let redirect = request(address, "GET", "/p/box");
    assert_eq!(redirect.status, 308);
    assert_eq!(redirect.header("location"), Some("/p/box/"));
    let post = request(address, "POST", "/");
    assert_eq!(post.status, 405);
}

/// Proves an empty dashboard serves the build page and keeps operations working.
///
/// Covers: rust-server/a-program-without-its-dashboard
#[test]
fn a_program_without_its_dashboard() {
    let (_server, address) = start(Dashboard::default());
    for path in ["/", "/p/box/"] {
        let response = request(address, "GET", path);
        assert_eq!(response.status, 200, "{path}");
        assert_eq!(
            response.header("content-type"),
            Some("text/html; charset=utf-8"),
            "{path}"
        );
        assert_eq!(response.header("cache-control"), Some("no-cache"));
        assert_eq!(response.header("content-security-policy"), Some(CSP));
        assert!(
            response.body.contains("<code>pnpm build</code>"),
            "{path}: {}",
            response.body
        );
    }
    let asset = request(address, "GET", "/assets/index-JvbK_tRa.js");
    assert_eq!(asset.status, 404);
    assert_eq!(asset.body, r#"{"error":"not found"}"#);
    let operation = request(address, "GET", "/api/echo/hi");
    assert_eq!(operation.status, 200);
}
