//! Tests of `--dry-run`.

use super::*;

#[test]
fn a_dry_run_says_what_would_be_made_and_writes_nothing_anywhere() {
    let temp_dir = tempfile::tempdir().unwrap();
    let scratch = temp_dir.path().join("tmp");
    fs::create_dir(&scratch).unwrap();
    let mut process = interactive(temp_dir.path(), &["demo", "-y", "--no-agents", "--dry-run"]);
    process.env("TMPDIR", &scratch);

    let out = finish(&mut process);

    assert_ok(&out);
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    let project = temp_dir.path().join("demo");
    assert_eq!(
        said,
        format!(
            "base files\n  wrote .gitignore, CHANGELOG.md, LICENSE, README.md\n  \
             committed \"chore: add base files\"\n\
             Would generate demo at {}; nothing was written.\n",
            project.display()
        )
    );
    assert_eq!(files_in(temp_dir.path()), ["tmp"]);
    assert!(files_in(&scratch).is_empty());
}

#[test]
fn a_dry_run_never_pushes() {
    let temp_dir = tempfile::tempdir().unwrap();
    let missing = temp_dir.path().join("missing.git");

    let out = run_with_git(
        temp_dir.path(),
        &["demo", "--dry-run", "--remote", &missing.to_string_lossy()],
    );

    assert_ok(&out);
    assert!(!temp_dir.path().join("demo").exists());
}

#[test]
fn a_dry_run_refuses_a_target_that_exists_like_a_real_run() {
    let temp_dir = tempfile::tempdir().unwrap();
    fs::create_dir(temp_dir.path().join("demo")).unwrap();

    let out = run_with_git(temp_dir.path(), &["demo", "--dry-run"]);

    assert_fails(&out, "already exists");
}
