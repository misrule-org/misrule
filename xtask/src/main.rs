mod languages;
use std::{env, path::Path, process::Command};

const MIN_LINES: &str = "70";
const IGNORE: &str = r"[/\\]main\.rs$";

type Result = std::result::Result<(), String>;

fn main() {
    let task = env::args().nth(1).unwrap_or_default();
    let result = match task.as_str() {
        "check" => check(),
        "test" => test(),
        "coverage" => coverage(false),
        "coverage-open" => coverage(true),
        "deny" => deny(),
        "docs" => docs(false),
        "docs-open" => docs(true),
        "ci" => check()
            .and_then(|()| deny())
            .and_then(|()| doctest())
            .and_then(|()| docs(false))
            .and_then(|()| coverage(false)),
        "i18n" => i18n(),
        _ => Err(
            "usage: cargo xtask <check|ci|coverage|coverage-open|deny|docs|docs-open|test>".into(),
        ),
    };

    if let Err(message) = result {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}

fn i18n() -> Result {
    languages::update()
}

fn deny() -> Result {
    cargo(&["deny", "--all-features", "check"])
}

fn docs(open: bool) -> Result {
    // Clean up old docs.
    cargo(&["clean", "--doc"])?;

    let mut args = vec!["doc", "--no-deps", "--workspace", "--exclude", "xtask"];

    if open {
        args.extend(["--open"]);
    }
    cargo(&args)
}
fn check() -> Result {
    cargo(&["fmt", "--all", "--check"])?;
    cargo(&[
        "clippy",
        "--workspace",
        "--all-targets",
        "--all-features",
        "--",
        "-D",
        "warnings",
    ])
}

fn test() -> Result {
    cargo(&[
        "nextest",
        "run",
        "--workspace",
        "--exclude",
        "xtask",
        "--all-features",
    ])?;
    doctest()
}

/// Nextest does not run doctests so we do our own step
fn doctest() -> Result {
    cargo(&[
        "test",
        "--doc",
        "--workspace",
        "--exclude",
        "xtask",
        "--all-features",
    ])
}

fn coverage(open: bool) -> Result {
    cargo(&["llvm-cov", "clean", "--workspace"])?;

    // Run the coverage tests and keep the raw data.
    cargo(&[
        "llvm-cov",
        "nextest",
        "--no-report",
        "--workspace",
        "--exclude",
        "xtask",
        "--all-features",
    ])?;

    // Then build the reports.
    report(&["--lcov", "--output-path", "target/lcov.info"])?;
    report(if open {
        &["--open"]
    } else {
        &["--html"]
    })?;
    report(&["--show-missing-lines", "--fail-under-lines", MIN_LINES])
}

fn report(args: &[&str]) -> Result {
    let mut all = vec!["llvm-cov", "report", "--ignore-filename-regex", IGNORE];
    all.extend(args);
    cargo(&all)
}

fn cargo(args: &[&str]) -> Result {
    println!("\n> cargo {}", args.join(" "));
    // Cargo tests CARGO to its own path when it runs us.
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args(args)
        .status()
        .map_err(|e| format!("could not start cargo: {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("`cargo {}` failed", args.join(" ")))
    }
}

#[allow(dead_code)]
fn packages_in(dir: &str) -> std::result::Result<Vec<String>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(dir);
    let entries = std::fs::read_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?;

    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.path().join("Cargo.toml").is_file() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }

    names.sort();
    Ok(names)
}
