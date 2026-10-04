//! End-to-end tests. Each one runs the compiled `forge` in a fresh temporary
//! directory and checks what it created, printed and returned.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

mod agents;
mod base_files;
mod commits;
mod doctor;
mod dry_run;
mod git;
mod interactive;
mod refusals;
mod remote;
mod report;
mod requirements;
mod rules;
mod rust;

/// A `forge` command that runs in `dir`, never prompts (`-y`) and leaves git
/// and the agent instructions out. Git ignores the machine's own configuration and reports `user.name`
/// as "Test Holder".
fn command(dir: &Path, args: &[&str]) -> Command {
    let mut process = interactive(dir, args);
    process.args(["-y", "--no-git", "--no-agents"]);
    process
}

/// Like `command`, but with exactly `args`, so forge may prompt.
fn interactive(dir: &Path, args: &[&str]) -> Command {
    let mut process = Command::new(env!("CARGO_BIN_EXE_forge"));
    process
        .arg("new")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_COUNT", "2")
        .env("GIT_CONFIG_KEY_0", "user.name")
        .env("GIT_CONFIG_VALUE_0", "Test Holder")
        .env("GIT_CONFIG_KEY_1", "user.email")
        .env("GIT_CONFIG_VALUE_1", "holder@example.com");
    process
}

fn finish(process: &mut Command) -> Output {
    process
        .output()
        .unwrap_or_else(|e| panic!("failed to run forge: {e}"))
}

fn run(dir: &Path, args: &[&str]) -> Output {
    finish(&mut command(dir, args))
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn assert_ok(out: &Output) {
    assert!(out.status.success(), "{}", stderr(out));
}

/// forge failed with its usual exit status and said `message`.
fn assert_fails(out: &Output, message: &str) {
    let said = stderr(out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains(message), "expected {message:?} in: {said}");
}

fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| {
            let entry = entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            entry.file_name().to_string_lossy().into_owned()
        })
        .collect();
    names.sort();
    names
}

fn read(dir: &Path, file: impl AsRef<Path>) -> String {
    let file = file.as_ref();
    fs::read_to_string(dir.join(file)).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// Runs `forge args -y` with git left on and the agent instructions left out.
fn run_with_git(dir: &Path, args: &[&str]) -> Output {
    let mut process = interactive(dir, args);
    process.args(["-y", "--no-agents"]);
    finish(&mut process)
}

/// Runs git in `dir`, ignoring the machine's own configuration.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap_or_else(|e| panic!("failed to run git: {e}"));
    assert!(out.status.success(), "{}", stderr(&out));
    String::from_utf8_lossy(&out.stdout).into_owned()
}
