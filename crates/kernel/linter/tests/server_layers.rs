//! Server layer name scan tests.

use osq_kernel_linter::{ForeignName, ScanError, server_layer_names, workspace_server_layers};
use std::fs;
use std::path::{Path, PathBuf};

/// The source each row of the name table reads.
const SOURCE: &str = concat!(
    "// a comment naming osq_kernel_loop and axum\n",
    "\n",
    "use axum::Router;\n",
    "\n",
    "const S: &str =\n",
    "    \"tokio\";\n",
    "m!(osq_kernel_loop, tokio);\n",
);

/// Covers: rust-linter/names-each-server-layer-refuses
#[test]
fn each_server_layer_refuses_its_names() {
    let rows: [(&str, &[(usize, &str)]); 9] = [
        ("crates/apps/server/src/http.rs", &[(7, "osq_kernel_loop")]),
        (
            "crates/apps/server/src/http/a.rs",
            &[(7, "osq_kernel_loop")],
        ),
        ("crates/apps/server/src/mcp/a.rs", &[(7, "osq_kernel_loop")]),
        (
            "crates/apps/server/src/dispatch.rs",
            &[(3, "axum"), (7, "tokio")],
        ),
        (
            "crates/apps/server/src/dispatch/a.rs",
            &[(3, "axum"), (7, "tokio")],
        ),
        ("crates/apps/server/src/serve.rs", &[]),
        ("crates/apps/server/src/https.rs", &[]),
        ("crates/apps/server/tests/http.rs", &[]),
        ("crates/apps/cli/src/http.rs", &[]),
    ];
    for (file, expected_names) in rows {
        let found = server_layer_names(file, SOURCE).expect("the source scans");
        let expected: Vec<ForeignName> = expected_names
            .iter()
            .map(|(line, name)| ForeignName {
                file: file.to_owned(),
                line: *line,
                name: (*name).to_owned(),
            })
            .collect();
        assert_eq!(expected, found, "file {file}");
        let shown: Vec<String> = found.iter().map(ToString::to_string).collect();
        let expected_shown: Vec<String> = expected_names
            .iter()
            .map(|(line, name)| format!("{file}:{line} names {name}"))
            .collect();
        assert_eq!(expected_shown, shown, "file {file}");
    }
}

/// Covers: rust-linter/names-each-server-layer-refuses
#[test]
fn dispatch_refuses_every_transport_and_http_only_the_kernel_prefix() {
    let transport = "axum hyper rmcp tokio tower";
    let found: Vec<String> = server_layer_names("crates/apps/server/src/dispatch.rs", transport)
        .expect("the source scans")
        .iter()
        .map(|name| name.name.clone())
        .collect();
    assert_eq!(vec!["axum", "hyper", "rmcp", "tokio", "tower"], found);
    let kernel = "osq_kernel_x osq_core xosq_kernel_x osq_kernel";
    let found: Vec<String> = server_layer_names("crates/apps/server/src/http.rs", kernel)
        .expect("the source scans")
        .iter()
        .map(|name| name.name.clone())
        .collect();
    assert_eq!(vec!["osq_kernel_x"], found);
}

/// Covers: rust-linter/broken-server-source
#[test]
fn broken_server_source_reports_the_file_and_line() {
    let file = "crates/apps/server/src/http.rs";
    let error = server_layer_names(file, "fn a() {}\n)").expect_err("the source is broken");
    match error {
        ScanError::Parse {
            path,
            line,
            message,
        } => {
            assert_eq!(PathBuf::from(file), path);
            assert_eq!(2, line);
            assert_ne!(message, "");
        }
        other => panic!("expected a parse error, got {other}"),
    }
    let none = server_layer_names("crates/core/src/lib.rs", ")")
        .expect("a file outside the server is not read");
    assert_eq!(Vec::<ForeignName>::new(), none);
    let none = server_layer_names("crates/apps/server/src/https.rs", ")")
        .expect("a file of another layer is not read");
    assert_eq!(Vec::<ForeignName>::new(), none);
}

/// Creates a fresh scratch workspace folder for one case.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("creates the scratch root");
    root
}

/// Writes a file under `root`, creating its folders.
fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("creates the file's folder");
    }
    fs::write(path, text).expect("writes the file");
}

/// Covers: rust-linter/a-workspace-with-a-server
#[test]
fn workspace_with_a_server_reports_its_names() {
    let root = scratch("server-layers-workspace");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/core\", \"crates/apps/server\"]\n",
    );
    write_file(&root, "crates/core/src/lib.rs", "use axum::Router;\n");
    write_file(
        &root,
        "crates/apps/server/src/lib.rs",
        "use axum::Router;\n",
    );
    write_file(
        &root,
        "crates/apps/server/src/dispatch.rs",
        "use axum::Router;\n",
    );
    write_file(
        &root,
        "crates/apps/server/src/http/a.rs",
        "use osq_kernel_vcs::Git;\n",
    );
    let found: Vec<String> = workspace_server_layers(&root)
        .expect("the scratch workspace scans")
        .iter()
        .map(ToString::to_string)
        .collect();
    let expected = vec![
        "crates/apps/server/src/dispatch.rs:1 names axum".to_owned(),
        "crates/apps/server/src/http/a.rs:1 names osq_kernel_vcs".to_owned(),
    ];
    assert_eq!(expected, found);
}
