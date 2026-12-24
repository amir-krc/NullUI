//! Standalone Rust application manifests and CLI routing.

mod init;

use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Manifest of one NullUI application.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Manifest {
    /// Schema version; only version 3 is supported.
    pub project_version: u8,
    /// Safe package name.
    pub name: String,
    /// NullUI release the application was created with.
    pub nullui_version: String,
}

/// Reports whether `name` is a safe package and directory name.
fn valid_name(name: &str) -> bool {
    name.len() <= 64
        && name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Loads and validates a standalone project in `directory`.
///
/// # Errors
/// Returns an error for malformed or unsupported metadata.
pub(crate) fn load(directory: &Path) -> Result<Manifest, String> {
    let path = directory.join("nullui.json");
    let body = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let manifest: Manifest =
        serde_json::from_slice(&body).map_err(|error| format!("{}: {error}", path.display()))?;
    if manifest.project_version != 3 || !valid_name(&manifest.name) {
        return Err(format!(
            "{}: unsupported or invalid application manifest",
            path.display()
        ));
    }
    Ok(manifest)
}

/// Parses a standalone `init` invocation and creates its application.
///
/// # Errors
/// Returns a clear usage or filesystem error.
pub(crate) fn init(cwd: &Path, args: &[String]) -> Result<(), String> {
    let mut directory = cwd.to_path_buf();
    let mut name = None;
    let mut tasks = false;
    let mut arguments = args.iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "rust" => {}
            flag @ ("--dir" | "--name" | "--feature") => {
                let value = arguments
                    .next()
                    .ok_or_else(|| format!("{flag} needs a value"))?;
                match flag {
                    "--dir" => directory = cwd.join(value),
                    "--name" => name = Some(value.clone()),
                    _ if value == "tasks" => tasks = true,
                    _ => return Err(format!("unknown feature `{value}`; selectable: tasks")),
                }
            }
            unknown => {
                return Err(format!(
                    "unknown init argument `{unknown}`; use --dir, --name, or --feature"
                ));
            }
        }
    }
    let name = name.unwrap_or_else(|| {
        directory
            .file_name()
            .and_then(|part| part.to_str())
            .unwrap_or("")
            .to_owned()
    });
    if !valid_name(&name) {
        return Err("project name must use lowercase ASCII letters, digits, and hyphens, beginning with a letter; use --name".into());
    }
    init::create(&directory, &name, tasks)
}

/// Routes a check, format, build, dev, or run command for a standalone project.
///
/// # Errors
/// Returns an error for invalid flags or failed Cargo processes.
pub(crate) fn command(cwd: &Path, command: &str, args: &[String]) -> Result<(), String> {
    let mut directory: Option<PathBuf> = None;
    let mut release = false;
    let mut json = false;
    let mut check_format = false;
    for argument in args {
        match argument.as_str() {
            "dev" if command == "build" || command == "run" => release = false,
            "release" if command == "build" || command == "run" => release = true,
            "--json" if command == "check" => json = true,
            "--check" if command == "format" => check_format = true,
            value if value.starts_with('-') => {
                return Err(format!("unknown {command} option `{value}`"));
            }
            value if directory.is_none() => directory = Some(cwd.join(value)),
            value => return Err(format!("unexpected {command} argument `{value}`")),
        }
    }
    let directory = directory.unwrap_or_else(|| cwd.to_path_buf());
    load(&directory)?;
    let mut cargo = Command::new("cargo");
    cargo.arg(match command {
        "check" => "check",
        "format" => "fmt",
        "build" => "build",
        _ => "run",
    });
    cargo
        .arg("--manifest-path")
        .arg(directory.join("Cargo.toml"));
    if release {
        cargo.arg("--release");
    }
    if check_format {
        cargo.arg("--check");
    }
    if json {
        cargo.arg("--message-format=json");
    }
    let status = cargo
        .current_dir(&directory)
        .status()
        .map_err(|error| format!("cargo {command}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {command} exited with {status}"))
    }
}
