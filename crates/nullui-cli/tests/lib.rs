#![cfg(not(target_arch = "wasm32"))]

use nullui_cli::run_in;
use serde_json::Value;
use std::{fs, path::Path, process::Command};

/// Runs a CLI command against one isolated directory.
fn run(path: &Path, args: &[&str]) -> Result<(), String> {
    let arguments = args
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect::<Vec<_>>();
    run_in(path, &arguments)
}

#[test]
/// Init writes a pinned Rust application.
fn init_generates_a_rust_application() {
    let root = tempfile::tempdir().unwrap();
    run(
        root.path(),
        &["init", "--dir", "demo", "--feature", "tasks"],
    )
    .unwrap();
    let app = root.path().join("demo");
    let manifest: Value =
        serde_json::from_slice(&fs::read(app.join("nullui.json")).unwrap()).unwrap();
    assert_eq!(manifest["projectVersion"], 3);
    assert_eq!(manifest["name"], "demo");
    assert_eq!(manifest["nulluiVersion"], env!("CARGO_PKG_VERSION"));
    let cargo = fs::read_to_string(app.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("features = [\"tasks\"]"), "{cargo}");
    assert!(app.join("src/main.rs").is_file());
    assert!(run(root.path(), &["init", "--dir", "demo"]).is_err());
}

#[test]
/// Removed frameworks and malformed arguments are rejected before any write.
fn invalid_requests_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    for args in [
        &["init", "solid"][..],
        &["init", "react"],
        &["init", "--dir"],
        &["init", "--name", "Bad Name"],
        &["init", "--feature", "automation"],
        &["add", "button"],
        &["check"],
    ] {
        assert!(run(root.path(), args).is_err(), "{args:?}");
    }
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
/// Help and overview describe only the Rust commands.
fn help_and_overview_work_outside_an_app() {
    let root = tempfile::tempdir().unwrap();
    for args in [&[][..], &["--help"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_nullui"))
            .args(args)
            .current_dir(root.path())
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("nullui init"), "{text}");
        assert!(!text.contains("solid"), "{text}");
    }
}

#[test]
/// Update option errors return before making a network request.
fn invalid_update_options_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    assert!(run(root.path(), &["update", "--force"]).is_err());
}
