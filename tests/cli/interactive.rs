//! Tests of the prompts, seen from the outside: what they ask, and what happens without a terminal.

use super::*;

#[test]
fn a_bad_name_is_refused_before_any_prompt() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = finish(&mut interactive(temp_dir.path(), &["a/b"]));

    assert_fails(&out, "invalid project name");
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn without_a_terminal_the_error_names_the_flags_that_answer() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = finish(&mut interactive(temp_dir.path(), &["demo"]));

    assert_fails(&out, "-y");
    assert!(stderr(&out).contains("--dir"), "{}", stderr(&out));
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn without_a_terminal_the_holder_prompt_names_the_flags_that_answer() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = tempfile::tempdir().unwrap();
    let mut process = interactive(
        temp_dir.path(),
        &[
            "demo",
            "--dir",
            "demo",
            "--no-readme",
            "--no-changelog",
            "--no-gitignore",
        ],
    );
    process.env("PATH", bin_dir.path());

    let out = finish(&mut process);

    assert_fails(&out, "--holder");
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn a_missing_name_cannot_be_defaulted_so_the_error_says_to_pass_it() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = finish(&mut interactive(temp_dir.path(), &["-y"]));

    assert_fails(&out, "project name");
}

#[test]
fn an_existing_dir_is_refused_before_the_name_is_prompted_for() {
    let temp_dir = tempfile::tempdir().unwrap();
    fs::create_dir(temp_dir.path().join("taken")).unwrap();

    let out = finish(&mut interactive(temp_dir.path(), &["--dir", "taken"]));

    assert_fails(&out, "already exists");
}

/// A prompt reading raw bytes turns Ctrl+C into a real SIGINT to forge (see
/// `interactive::restore_cursor_on_ctrl_c`); a plain hang stands in for a
/// prompt here, since sending it needs no terminal to reach forge.
#[test]
fn ctrl_c_exits_the_way_an_uncaught_signal_normally_would() {
    use std::os::unix::fs::PermissionsExt;

    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = tempfile::tempdir().unwrap();
    let git = bin_dir.path().join("git");
    fs::write(&git, "#!/bin/sh\nexec /bin/sleep 5\n").unwrap();
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_forge"))
        .args(["new", "demo", "-y"])
        .current_dir(temp_dir.path())
        .env("PATH", bin_dir.path())
        .spawn()
        .unwrap_or_else(|e| panic!("failed to run forge: {e}"));
    std::thread::sleep(std::time::Duration::from_millis(300));

    let killed = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap_or_else(|e| panic!("failed to run kill: {e}"));
    assert!(killed.success());

    let status = child
        .wait()
        .unwrap_or_else(|e| panic!("failed to wait for forge: {e}"));
    assert_eq!(status.code(), Some(130));
}

#[test]
fn without_a_terminal_the_git_prompt_names_the_flags_that_answer() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = finish(&mut interactive(
        temp_dir.path(),
        &[
            "demo",
            "--dir",
            "demo",
            "--no-license",
            "--no-readme",
            "--no-language",
        ],
    ));

    assert_fails(&out, "--no-git");
    assert!(files_in(temp_dir.path()).is_empty());
}
