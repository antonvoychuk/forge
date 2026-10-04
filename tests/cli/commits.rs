//! Tests of how the parts of a project are committed.

use super::*;

const BASE: &str = "The starting point every new repository needs.";
const SCAFFOLD: &str = "A Cargo project ready to build, lint and test.";
const AGENTS: &str = "Project-specific conventions, so a coding agent isn't left guessing\nthem.";

/// Runs `forge args -y` with git and the agent instructions left on.
fn run_full(dir: &Path, args: &[&str]) -> Output {
    let mut process = interactive(dir, args);
    process.arg("-y");
    finish(&mut process)
}

#[test]
fn a_single_commit_holds_everything_under_one_combined_message() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(
        temp_dir.path(),
        &["demo", "--language", "rust", "--single-commit"],
    );

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        git(&project, &["log", "--format=%B"]),
        format!(
            "chore: add base files, rust scaffold and agent instructions\n\n{BASE}\n\
             {SCAFFOLD}\n{AGENTS}\n\n"
        )
    );
    assert_eq!(git(&project, &["rev-list", "--count", "HEAD"]), "1\n");
    assert_eq!(git(&project, &["status", "--porcelain"]), "");
}

#[test]
fn split_commits_each_part_on_its_own_like_a_run_without_the_flag() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo", "--language", "rust", "--split"]);

    assert_ok(&out);
    assert_eq!(
        git(&temp_dir.path().join("demo"), &["log", "--format=%s"]),
        "chore: add agent instructions\nchore: add rust scaffold\nchore: add base files\n"
    );
}

#[test]
fn the_message_only_names_the_parts_that_were_written() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(
        temp_dir.path(),
        &[
            "demo",
            "--no-agents",
            "--no-ci",
            "--language",
            "rust",
            "--single-commit",
        ],
    );

    assert_ok(&out);
    assert_eq!(
        git(&temp_dir.path().join("demo"), &["log", "--format=%B"]),
        format!("chore: add base files and rust scaffold\n\n{BASE}\n{SCAFFOLD}\n\n")
    );
}

#[test]
fn no_commit_body_leaves_only_the_subject() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(
        temp_dir.path(),
        &["demo", "--no-agents", "--no-commit-body"],
    );

    assert_ok(&out);
    assert_eq!(
        git(&temp_dir.path().join("demo"), &["log", "--format=%B"]),
        "chore: add base files\n\n"
    );
}

#[test]
fn no_commit_body_applies_to_a_combined_commit_too() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(
        temp_dir.path(),
        &[
            "demo",
            "--language",
            "rust",
            "--single-commit",
            "--no-commit-body",
        ],
    );

    assert_ok(&out);
    assert_eq!(
        git(&temp_dir.path().join("demo"), &["log", "--format=%B"]),
        "chore: add base files, rust scaffold and agent instructions\n\n"
    );
}

#[test]
fn verbose_names_the_one_commit_that_holds_every_part() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(
        temp_dir.path(),
        &["demo", "--language", "rust", "--single-commit", "-v"],
    );

    assert_ok(&out);
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        said.contains(
            "committed all of it as \"chore: add base files, rust scaffold and agent instructions\"\n"
        ),
        "{said}"
    );
    assert!(!said.contains("  committed \""), "{said}");
}
