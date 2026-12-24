//! Transactional creation of one Rust application directory.

use super::Manifest;
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[path = "../../tests/standalone/init/rollback.rs"]
mod tests;

/// Creates the complete application named `name` in `directory`.
///
/// `tasks` enables the runtime's async tasks feature.
///
/// # Errors
/// Returns an error before mutation for path conflicts, or after rolling back
/// filesystem writes when file staging or placement fails.
pub(super) fn create(directory: &Path, name: &str, tasks: bool) -> Result<(), String> {
    let files = source_files(name, tasks)?;
    preflight(directory, &files)?;
    install(directory, &files)?;
    println!("Created {}", directory.display());
    println!("Next: cd {} && nullui run", directory.display());
    Ok(())
}

/// Builds the app's file map.
///
/// # Errors
/// Returns an error when the manifest cannot be serialized.
fn source_files(name: &str, tasks: bool) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let version = env!("CARGO_PKG_VERSION");
    let manifest = Manifest {
        project_version: 3,
        name: name.into(),
        nullui_version: version.into(),
    };
    let manifest = serde_json::to_string_pretty(&manifest).map_err(|error| error.to_string())?;
    let features = if tasks {
        ", features = [\"tasks\"]"
    } else {
        ""
    };
    let cargo = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = \"1.89\"\n\n[dependencies]\nnullui-runtime = {{ version = \"={version}\"{features} }}\n"
    );
    let readme = format!(
        "# {name}\n\nNullUI {version} application.\n\n```sh\nnullui check\nnullui run\nnullui build release\n```\n"
    );
    Ok([
        ("nullui.json", format!("{manifest}\n")),
        ("Cargo.toml", cargo),
        ("src/main.rs", include_str!("template.rs").to_owned()),
        ("README.md", readme),
        (".gitignore", "target/\n*.log\n".to_owned()),
    ]
    .into_iter()
    .map(|(path, body)| (PathBuf::from(path), body.into_bytes()))
    .collect())
}

/// Checks every output path before creating the staging directory.
///
/// # Errors
/// Returns an error if any output would overwrite a file or traverse a symlink.
fn preflight(directory: &Path, files: &BTreeMap<PathBuf, Vec<u8>>) -> Result<(), String> {
    if directory.is_symlink() {
        return Err(format!("{} is a symlink", directory.display()));
    }
    if directory.exists() && !directory.is_dir() {
        return Err(format!("{} is not a directory", directory.display()));
    }
    for relative in files.keys() {
        if !relative
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
        {
            return Err(format!("unsafe generated path {}", relative.display()));
        }
        let path = directory.join(relative);
        for parent in path.ancestors().take_while(|parent| *parent != directory) {
            if parent.is_symlink() {
                return Err(format!("symlink conflict: {}", parent.display()));
            }
            if parent.exists() && !parent.is_dir() {
                return Err(format!(
                    "generated file already exists: {}",
                    parent.display()
                ));
            }
        }
        if path.exists() || path.is_symlink() {
            return Err(format!("generated file already exists: {}", path.display()));
        }
    }
    Ok(())
}

/// Stages generated files and moves them into the final directory with rollback.
///
/// # Errors
/// Returns an error after removing files created by this call.
fn install(directory: &Path, files: &BTreeMap<PathBuf, Vec<u8>>) -> Result<(), String> {
    let parent = directory
        .parent()
        .ok_or("application directory has no parent")?;
    if !parent.is_dir() {
        return Err(format!(
            "parent directory does not exist: {}",
            parent.display()
        ));
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let stage = parent.join(format!(".nullui-init-{}-{stamp}", std::process::id()));
    fs::create_dir(&stage).map_err(|error| format!("{}: {error}", stage.display()))?;
    let staged = (|| -> Result<(), String> {
        for (relative, body) in files {
            let path = stage.join(relative);
            fs::create_dir_all(path.parent().ok_or("generated path lacks parent")?)
                .map_err(|error| error.to_string())?;
            fs::write(&path, body).map_err(|error| format!("{}: {error}", path.display()))?;
        }
        Ok(())
    })();
    if let Err(error) = staged {
        let _ = fs::remove_dir_all(&stage);
        return Err(error);
    }
    if !directory.exists() {
        return fs::rename(&stage, directory).map_err(|error| {
            let _ = fs::remove_dir_all(&stage);
            format!("{}: {error}", directory.display())
        });
    }
    let mut installed = Vec::new();
    let result = (|| -> Result<(), String> {
        for relative in files.keys() {
            let output = directory.join(relative);
            fs::create_dir_all(output.parent().ok_or("generated path lacks parent")?)
                .map_err(|error| error.to_string())?;
            fs::rename(stage.join(relative), &output)
                .map_err(|error| format!("{}: {error}", output.display()))?;
            installed.push(output);
        }
        Ok(())
    })();
    if result.is_err() {
        for path in installed {
            let _ = fs::remove_file(path);
        }
    }
    let _ = fs::remove_dir_all(&stage);
    result
}
