//! Server tests: the `[serve.server]` table and the project's name in paths.

use std::path::Path;

use osq_kernel_config::{ConfigError, ServerConfig, parse_config};

/// The default server settings.
fn defaults() -> ServerConfig {
    ServerConfig {
        port: 4174,
        name: None,
        project: None,
    }
}

/// Parses `[serve.server]` with `lines` under it.
fn parse_server(lines: &str) -> Result<ServerConfig, ConfigError> {
    let text = if lines.is_empty() {
        String::from("[serve.server]")
    } else {
        format!("[serve.server]\n{lines}")
    };
    parse_config(&text).map(|config| config.serve.server)
}

/// The error a `serve.server.port` outside its range gives.
fn bad_port() -> Result<ServerConfig, ConfigError> {
    Err(ConfigError::InvalidValue {
        key: "serve.server.port".to_owned(),
        reason: "must be an integer from 1 through 65535".to_owned(),
    })
}

/// The error a `serve.server.project` that is not a project name gives.
fn bad_project() -> Result<ServerConfig, ConfigError> {
    Err(ConfigError::InvalidValue {
        key: "serve.server.project".to_owned(),
        reason: "must hold only letters, digits, '.', '_' and '-'".to_owned(),
    })
}

/// Proves every row of the server keys table.
///
/// Covers: rust-config/server-keys
#[test]
fn server_keys() {
    assert_eq!(
        parse_config("").map(|config| config.serve.server),
        Ok(defaults()),
        "for an empty config"
    );
    assert_eq!(parse_server(""), Ok(defaults()), "for no lines");
    let rows: [(&str, Result<ServerConfig, ConfigError>); 13] = [
        (
            "port = 1\nname = \"Box one\"\nproject = \"a.b_c-1\"",
            Ok(ServerConfig {
                port: 1,
                name: Some("Box one".to_owned()),
                project: Some("a.b_c-1".to_owned()),
            }),
        ),
        (
            "port = 65535",
            Ok(ServerConfig {
                port: 65535,
                ..defaults()
            }),
        ),
        ("port = 0", bad_port()),
        ("port = 65536", bad_port()),
        (
            "port = \"1\"",
            Err(ConfigError::WrongType {
                key: "serve.server.port".to_owned(),
                expected: "an integer",
            }),
        ),
        (
            "name = \"\"",
            Err(ConfigError::InvalidValue {
                key: "serve.server.name".to_owned(),
                reason: "must be a non-empty string".to_owned(),
            }),
        ),
        ("project = \"a/b\"", bad_project()),
        ("project = \".\"", bad_project()),
        ("project = \"..\"", bad_project()),
        ("project = \"\"", bad_project()),
        (
            "project = 5",
            Err(ConfigError::WrongType {
                key: "serve.server.project".to_owned(),
                expected: "a string",
            }),
        ),
        (
            "buildCheckSeconds = 5",
            Err(ConfigError::UnknownKey {
                key: "serve.server.buildCheckSeconds".to_owned(),
            }),
        ),
        (
            "[serve]\nserver = 1",
            Err(ConfigError::WrongType {
                key: "serve.server".to_owned(),
                expected: "a table",
            }),
        ),
    ];
    for (lines, expected) in rows {
        let actual = if lines.starts_with('[') {
            parse_config(lines).map(|config| config.serve.server)
        } else {
            parse_server(lines)
        };
        assert_eq!(actual, expected, "for {lines:?}");
    }
}

/// Proves the project's name in the server's paths comes from the config or the
/// root's last part.
///
/// Covers: rust-config/project-name-in-paths
#[test]
fn project_name_in_paths() {
    let server = defaults();
    let rows = [
        ("/work/osq", "osq"),
        ("/work/My appé/", "My-app-"),
        ("/work/a.b_c-1", "a.b_c-1"),
        ("/", "project"),
    ];
    for (root, expected) in rows {
        assert_eq!(server.project_name(Path::new(root)), expected, "for {root}");
    }
    let named = ServerConfig {
        project: Some("box".to_owned()),
        ..defaults()
    };
    assert_eq!(named.project_name(Path::new("/work/osq")), "box");
}
