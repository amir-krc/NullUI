//! Project scaffolding and build commands for NullUI Rust applications.
#![cfg(not(target_arch = "wasm32"))]

mod icons;
mod standalone;
mod update;

use std::{env, path::Path, process::Command};

const HELP: &str = "NullUI CLI\n\nUsage:\n  nullui init [rust] [--dir PATH] [--name NAME] [--feature tasks]\n  nullui check [path] [--json]\n  nullui format [path] [--check]\n  nullui build [path] [dev|release]\n  nullui run [path] [dev|release]\n  nullui dev [path]\n  nullui icon <source.png>\n  nullui doctor\n  nullui update [--check]\n";
#[cfg(windows)]
const C_COMPILER: (&str, &str) = ("cl", "https://rust-lang.org/tools/install/");
#[cfg(target_os = "macos")]
const C_COMPILER: (&str, &str) = ("clang", "https://developer.apple.com/xcode/resources/");
#[cfg(all(not(windows), not(target_os = "macos")))]
const C_COMPILER: (&str, &str) = (
    "cc",
    "https://github.com/kakaxvpn-ctrl/NullUI/blob/main/scripts/install-linux-ci.sh",
);

/// Runs one CLI command from the current directory.
/// `args` excludes the executable name. Returns an error for invalid input,
/// missing prerequisites, or failed child commands.
///
/// # Errors
/// Returns a human-readable error for invalid arguments or failed work.
pub fn run(args: Vec<String>) -> Result<(), String> {
    let cwd = env::current_dir().map_err(|error| error.to_string())?;
    run_in(&cwd, &args)
}

/// Runs a CLI command relative to `cwd`; useful for embedding and integration tests.
/// `args` excludes the executable name. Returns an error for invalid input or work.
///
/// # Errors
/// Returns a human-readable error for invalid arguments or failed work.
pub fn run_in(cwd: &Path, args: &[String]) -> Result<(), String> {
    match args {
        [] | [_, ..]
            if matches!(
                args.first().map(String::as_str),
                Some("--help" | "-h" | "help")
            ) =>
        {
            print!("{HELP}");
            Ok(())
        }
        [] => overview(cwd),
        [command, options @ ..] if command == "init" => standalone::init(cwd, options),
        [command] if command == "doctor" => doctor(),
        [command, options @ ..] if command == "update" => update::run(options),
        [command, source] if command == "icon" => icons::generate(cwd, Path::new(source)),
        [command, options @ ..]
            if matches!(
                command.as_str(),
                "check" | "format" | "build" | "run" | "dev"
            ) =>
        {
            standalone::command(cwd, command, options)
        }
        _ => Err(format!("invalid command; run `nullui --help`\n{HELP}")),
    }
}

/// Prints a concise start screen for the current operating system and project.
/// `cwd` is used to show the active NullUI project when present.
///
/// # Errors
/// Returns an error only if standard output cannot be written.
pub fn overview(cwd: &Path) -> Result<(), String> {
    use std::io::Write;
    let project = standalone::load(cwd).ok();
    let context = project.map_or_else(|| "NullUI workspace".to_owned(), |app| app.name);
    let rust = if available("cargo") && available("rustc") {
        "ready"
    } else {
        "missing"
    };
    let message = format!(
        "NullUI {}  ·  Rust CLI\n\nSystem   {} / {}\nProject  {context}\nTools    Rust {rust}\n\nGet started\n  nullui init --dir my-app      Create a native Rust app\n  nullui doctor                 Check build prerequisites\n  nullui --help                 All commands\n\nhttps://github.com/kakaxvpn-ctrl/NullUI\n",
        env!("CARGO_PKG_VERSION"),
        env::consts::OS,
        env::consts::ARCH
    );
    std::io::stdout()
        .write_all(message.as_bytes())
        .map_err(|error| error.to_string())
}

/// Returns whether `tool` can be started from the current PATH.
fn available(tool: &str) -> bool {
    Command::new(tool).arg("--version").output().is_ok()
}

/// Checks native build prerequisites and prints official installation references.
/// Returns an error when a required executable is unavailable.
///
/// # Errors
/// Returns a combined list of missing prerequisites.
pub fn doctor() -> Result<(), String> {
    let mut missing = Vec::new();
    println!("System: {} / {}", env::consts::OS, env::consts::ARCH);
    for (tool, url) in [
        ("cargo", "https://rust-lang.org/tools/install/"),
        ("rustc", "https://rust-lang.org/tools/install/"),
        ("git", "https://git-scm.com/downloads"),
    ] {
        if available(tool) {
            println!("✓ {tool}");
        } else {
            missing.push(format!("{tool} missing — install: {url}"));
        }
    }
    let (compiler, link) = C_COMPILER;
    if available(compiler) {
        println!("✓ C compiler ({compiler})");
    } else {
        missing.push(format!("C compiler ({compiler}) missing — install: {link}"));
    }
    #[cfg(target_os = "linux")]
    {
        if available("pkg-config") {
            println!("✓ pkg-config");
        } else {
            missing.push("pkg-config missing — install: https://github.com/kakaxvpn-ctrl/NullUI/blob/main/scripts/install-linux-ci.sh".into());
        }
        for library in ["wayland-client", "xkbcommon", "egl"] {
            if Command::new("pkg-config")
                .args(["--exists", library])
                .status()
                .is_ok_and(|status| status.success())
            {
                println!("✓ {library}");
            } else {
                missing.push(format!("{library} development library missing — see https://github.com/kakaxvpn-ctrl/NullUI/blob/main/scripts/install-linux-ci.sh"));
            }
        }
        println!("Optional WebView: GTK 3 + WebKitGTK 4.1 (https://github.com/tauri-apps/wry)");
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "missing prerequisites:\n  {}",
            missing.join("\n  ")
        ))
    }
}
