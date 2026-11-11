//! Proves the two manifest readers row by row.

#[path = "../src/feature/manifests.rs"]
mod source_manifests;

/// One row of "Crates a Cargo manifest declares".
struct CargoRow {
    /// The manifest text.
    text: &'static str,
    /// The names the reader gives, or its error.
    result: Result<&'static [&'static str], &'static str>,
}

/// One row of "Packages a package manifest declares".
struct PackageRow {
    /// The manifest text.
    text: &'static str,
    /// The names the reader gives.
    names: &'static [&'static str],
}

/// Every "Crates a Cargo manifest declares" row, in table order.
const CARGO_ROWS: &[CargoRow] = &[
    CargoRow {
        text: "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1.0\"\n",
        result: Ok(&["serde"]),
    },
    CargoRow {
        text: "[dependencies]\nserde = { version = \"1\", features = [\"derive\"] }\n\n[dev-dependencies]\ninsta = \"1\"\n\n[build-dependencies]\ncc = \"1\"\n",
        result: Ok(&["cc", "insta", "serde"]),
    },
    CargoRow {
        text: "[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n[target.x86_64-pc-windows-msvc.dev-dependencies]\nwinapi = \"0.3\"\n",
        result: Ok(&["libc", "winapi"]),
    },
    CargoRow {
        text: "[workspace]\nmembers = [\n  \"crates/core\", # core\n  \"crates/cli\",\n]\n\n[workspace.dependencies]\nanyhow = \"1\"\n",
        result: Ok(&["anyhow"]),
    },
    CargoRow {
        text: "[workspace.dev-dependencies]\nanyhow = \"1\"\n",
        result: Ok(&[]),
    },
    CargoRow {
        text: "[dependencies.tokio]\nversion = \"1\"\nfeatures = [\"full\"]\n",
        result: Ok(&["tokio"]),
    },
    CargoRow {
        text: "[dependencies]\njson = { package = \"serde_json\", version = \"1\" }\n",
        result: Ok(&["serde_json"]),
    },
    CargoRow {
        text: "[dependencies.yaml]\npackage = \"serde_yaml\"\nversion = \"0.9\"\n",
        result: Ok(&["serde_yaml"]),
    },
    CargoRow {
        text: "[dependencies]\nanyhow.workspace = true\n\"quoted-name\" = \"1\"\n",
        result: Ok(&["anyhow", "quoted-name"]),
    },
    CargoRow {
        text: "[dependencies]\nserde = \"1\"\n[dev-dependencies]\nserde = \"1\"\n",
        result: Ok(&["serde"]),
    },
    CargoRow {
        text: "[package]\ndescription = \"\"\"\n[dependencies]\nfake = \"1\"\n\"\"\"\n[dependencies]\nreal = \"1\" # comment\n",
        result: Ok(&["real"]),
    },
    CargoRow {
        text: "[package]\nname = \"app\"\n[features]\ndefault = [\"serde\"]\n",
        result: Ok(&[]),
    },
    CargoRow {
        text: "[dependencies]\nserde = \"1.0\n",
        result: Err("line 2: cannot read this TOML"),
    },
    CargoRow {
        text: "[dependencies]\nserde = { version = \"1\"\n",
        result: Err("line 2: cannot read this TOML"),
    },
    CargoRow {
        text: "[dependencies\nserde = \"1\"\n",
        result: Err("line 1: cannot read this TOML"),
    },
    CargoRow {
        text: "[dependencies]\nserde \"1\"\n",
        result: Err("line 2: cannot read this TOML"),
    },
    CargoRow {
        text: "[dependencies]\nserde = \"1\" extra\n",
        result: Err("line 2: cannot read this TOML"),
    },
];

/// Every "Packages a package manifest declares" row, in table order.
const PACKAGE_ROWS: &[PackageRow] = &[
    PackageRow {
        text: "{\"dependencies\":{\"yaml\":\"1\",\"chokidar\":\"4\"},\"devDependencies\":{\"tsx\":\"4\"}}",
        names: &["chokidar", "tsx", "yaml"],
    },
    PackageRow {
        text: "{\"peerDependencies\":{\"a\":\"1\"},\"optionalDependencies\":{\"b\":\"1\"},\"dependencies\":{\"a\":\"2\"}}",
        names: &["a", "b"],
    },
    PackageRow {
        text: "{\"name\":\"app\",\"scripts\":{\"vue\":\"x\"}}",
        names: &[],
    },
    PackageRow {
        text: "{\"dependencies\":[\"vue\"]}",
        names: &[],
    },
    PackageRow {
        text: "not json",
        names: &[],
    },
    PackageRow {
        text: "[1]",
        names: &[],
    },
];

/// Gives a row's expected names as owned strings.
fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Proves every "Crates a Cargo manifest declares" row.
///
/// Covers: rust-run/crates-a-cargo-manifest-declares
#[test]
fn crates_a_cargo_manifest_declares() {
    for row in CARGO_ROWS {
        let actual =
            source_manifests::names("Cargo.toml", row.text).expect("Cargo.toml is a manifest");
        match (actual, row.result) {
            (Ok(names), Ok(expected)) => assert_eq!(names, strings(expected), "{}", row.text),
            (Err(error), Err(expected)) => assert_eq!(error, expected, "{}", row.text),
            (actual, expected) => panic!(
                "{}: the reader gave {actual:?}, the row gives {expected:?}",
                row.text
            ),
        }
    }
}

/// Proves every "Packages a package manifest declares" row.
///
/// Covers: rust-run/packages-a-package-manifest-declares
#[test]
fn packages_a_package_manifest_declares() {
    for row in PACKAGE_ROWS {
        let actual =
            source_manifests::names("package.json", row.text).expect("package.json is a manifest");
        assert_eq!(actual, Ok(strings(row.names)), "{}", row.text);
    }
}

/// Proves a file with another name is not a manifest.
///
/// Covers: rust-run/crates-a-cargo-manifest-declares
/// Covers: rust-run/packages-a-package-manifest-declares
#[test]
fn another_file_name_is_not_a_manifest() {
    assert!(source_manifests::names("Cargo.lock", "[dependencies]\nserde = \"1\"\n").is_none());
}
