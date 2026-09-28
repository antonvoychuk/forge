//! Tests of the programs forge needs, using stand-ins on `PATH`.

use super::*;

/// A directory holding one program, whose body is `script`, for a `PATH` that
/// lets forge find only what a test allows.
pub(super) fn bin_dir_with(program: &str, script: &str) -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;

    let bin_dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temporary directory: {e}"));
    let path = bin_dir.path().join(program);
    fs::write(&path, format!("#!/bin/sh\n{script}\n"))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    bin_dir
}

#[test]
fn without_a_license_git_is_not_needed() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = finish(
        command(temp_dir.path(), &["demo", "--no-license"])
            .env("PATH", temp_dir.path().join("no-such-dir")),
    );

    assert_ok(&out);
}

#[test]
fn a_missing_git_leaves_no_holder_to_use() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = temp_dir.path().join("bin");
    fs::create_dir(&bin_dir).unwrap();

    let out = finish(command(temp_dir.path(), &["demo"]).env("PATH", bin_dir));

    assert_fails(&out, "no name configured in git");
    assert!(stderr(&out).contains("--holder"));
    assert!(!temp_dir.path().join("demo").exists());
}

#[test]
fn a_git_that_is_too_old_is_refused_before_anything_is_written() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = bin_dir_with("git", "echo git version 2.25.1");
    let mut process = interactive(temp_dir.path(), &["demo", "--no-license", "-y"]);
    process.env("PATH", bin_dir.path());

    let out = finish(&mut process);

    assert_fails(&out, "git 2.25.1 is too old; 2.28 or newer is needed");
    assert!(stderr(&out).contains("--no-git"));
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn a_missing_git_is_refused_when_a_repository_is_wanted() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mut process = interactive(temp_dir.path(), &["demo", "--no-license", "-y"]);
    process.env("PATH", temp_dir.path().join("no-such-dir"));

    let out = finish(&mut process);

    assert_fails(&out, "git not found");
    assert!(stderr(&out).contains("--no-git"));
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn an_old_git_does_not_matter_when_git_is_not_used() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = bin_dir_with("git", "echo git version 2.25.1");
    let mut process = interactive(temp_dir.path(), &["demo", "--no-license", "--no-git", "-y"]);
    process.env("PATH", bin_dir.path());

    let out = finish(&mut process);

    assert_ok(&out);
    assert!(temp_dir.path().join("demo/README.md").exists());
}

#[test]
fn a_missing_cargo_is_refused_before_anything_is_written() {
    let temp_dir = tempfile::tempdir().unwrap();
    let empty_dir = tempfile::tempdir().unwrap();
    let mut process = interactive(
        temp_dir.path(),
        &[
            "demo",
            "--no-license",
            "--no-git",
            "--language",
            "rust",
            "-y",
        ],
    );
    process.env("PATH", empty_dir.path());

    let out = finish(&mut process);

    assert_fails(&out, "cargo not found");
    assert!(stderr(&out).contains("pass --no-language"));
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn a_cargo_that_does_not_run_is_refused_with_what_it_said() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = bin_dir_with("cargo", "echo 'no toolchain is selected' >&2; exit 1");
    let mut process = interactive(
        temp_dir.path(),
        &[
            "demo",
            "--no-license",
            "--no-git",
            "--language",
            "rust",
            "-y",
        ],
    );
    process.env("PATH", bin_dir.path());

    let out = finish(&mut process);

    assert_fails(&out, "cargo failed to run (no toolchain is selected)");
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn no_language_needs_no_cargo() {
    let temp_dir = tempfile::tempdir().unwrap();
    let empty_dir = tempfile::tempdir().unwrap();
    let mut process = interactive(temp_dir.path(), &["demo", "--no-license", "--no-git", "-y"]);
    process.env("PATH", empty_dir.path());

    let out = finish(&mut process);

    assert_ok(&out);
}

#[test]
fn cargo_is_run_with_the_stable_toolchain_selected() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = bin_dir_with(
        "cargo",
        &format!(
            "[ \"$RUSTUP_TOOLCHAIN\" = stable ] || {{ echo 'no toolchain is selected' >&2; exit 1; }}\nexec {} \"$@\"",
            env!("CARGO")
        ),
    );
    let mut path = std::ffi::OsString::from(bin_dir.path());
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap());
    let mut process = interactive(
        temp_dir.path(),
        &[
            "demo",
            "--no-license",
            "--no-git",
            "--language",
            "rust",
            "-y",
        ],
    );
    process.env("PATH", path).env_remove("RUSTUP_TOOLCHAIN");

    let out = finish(&mut process);

    assert_ok(&out);
    assert!(temp_dir.path().join("demo/Cargo.lock").exists());
}

#[test]
fn a_given_holder_needs_no_git() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = temp_dir.path().join("bin");
    fs::create_dir(&bin_dir).unwrap();

    let out = finish(command(temp_dir.path(), &["demo", "--holder", "Ada"]).env("PATH", bin_dir));

    assert_ok(&out);
    assert!(read(&temp_dir.path().join("demo"), "LICENSE").contains(" Ada\n"));
}
