//! Serve tests: the `[serve]` table and its `port`, `allowedHosts` and
//! `maxCalls` keys.

use osq_kernel_config::{ConfigError, ServeConfig, parse_config};

/// A successful expected result with the given fields.
fn ok(port: u16, allowed_hosts: &[&str], max_calls: u64) -> ServeConfig {
    ServeConfig {
        port,
        allowed_hosts: allowed_hosts
            .iter()
            .map(|host| (*host).to_owned())
            .collect(),
        max_calls,
    }
}

/// The error a refused value of `serve.allowedHosts` gives.
fn bad_host() -> Result<ServeConfig, ConfigError> {
    Err(ConfigError::InvalidValue {
        key: "serve.allowedHosts".to_owned(),
        reason: "must hold only host names, each name or name:port".to_owned(),
    })
}

/// The error a `serve.allowedHosts` value other than an array of strings gives.
fn bad_hosts_type() -> Result<ServeConfig, ConfigError> {
    Err(ConfigError::WrongType {
        key: "serve.allowedHosts".to_owned(),
        expected: "an array of strings",
    })
}

/// The error a refused `serve.port` gives.
fn bad_port() -> Result<ServeConfig, ConfigError> {
    Err(ConfigError::InvalidValue {
        key: "serve.port".to_owned(),
        reason: "must be an integer from 0 through 65535".to_owned(),
    })
}

/// Proves every row of the serve keys table.
///
/// Covers: rust-config/serve-keys
#[test]
fn serve_keys() {
    let rows: [(&str, Result<ServeConfig, ConfigError>); 17] = [
        ("", Ok(ok(4173, &[], 8))),
        ("[serve]", Ok(ok(4173, &[], 8))),
        ("[serve]\nport = 0", Ok(ok(0, &[], 8))),
        ("[serve]\nport = 65535", Ok(ok(65535, &[], 8))),
        ("[serve]\nport = 65536", bad_port()),
        ("[serve]\nport = -1", bad_port()),
        (
            "[serve]\nport = \"80\"",
            Err(ConfigError::WrongType {
                key: "serve.port".to_owned(),
                expected: "an integer",
            }),
        ),
        (
            "[serve]\nallowedHosts = [\"box.example.ts.net\", \"box:8443\"]",
            Ok(ok(4173, &["box.example.ts.net", "box:8443"], 8)),
        ),
        ("[serve]\nallowedHosts = [\"\"]", bad_host()),
        ("[serve]\nallowedHosts = [\"a b\"]", bad_host()),
        ("[serve]\nallowedHosts = [\"https://box\"]", bad_host()),
        ("[serve]\nallowedHosts = [1]", bad_hosts_type()),
        ("[serve]\nallowedHosts = \"box\"", bad_hosts_type()),
        ("[serve]\nmaxCalls = 2", Ok(ok(4173, &[], 2))),
        (
            "[serve]\nmaxCalls = 0",
            Err(ConfigError::InvalidValue {
                key: "serve.maxCalls".to_owned(),
                reason: "must be a positive integer".to_owned(),
            }),
        ),
        (
            "[serve]\nhost = \"0.0.0.0\"",
            Err(ConfigError::UnknownKey {
                key: "serve.host".to_owned(),
            }),
        ),
        (
            "serve = true",
            Err(ConfigError::WrongType {
                key: "serve".to_owned(),
                expected: "a table",
            }),
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).map(|config| config.serve),
            expected,
            "for {text:?}"
        );
    }
}
