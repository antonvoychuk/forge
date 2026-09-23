//! Tests of the repository.

use super::*;

#[test]
fn a_default_run_starts_a_repository_on_main_and_leaves_the_files_alone() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(git(&project, &["branch", "--show-current"]), "main\n");
    assert_eq!(git(&project, &["rev-list", "--all", "--count"]), "0\n");
    assert_eq!(
        git(&project, &["status", "--porcelain"]),
        "?? .gitignore\n?? CHANGELOG.md\n?? LICENSE\n?? README.md\n"
    );
}

#[test]
fn no_git_leaves_git_out_altogether() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo", "--no-git"]);

    assert_ok(&out);
    assert!(!temp_dir.path().join("demo/.git").exists());
}

#[test]
fn with_no_files_there_is_still_a_repository() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(
        temp_dir.path(),
        &[
            "demo",
            "--no-readme",
            "--no-license",
            "--no-changelog",
            "--no-gitignore",
        ],
    );

    assert_ok(&out);
    assert_eq!(files_in(&temp_dir.path().join("demo")), [".git"]);
}

#[test]
fn a_git_dir_in_the_environment_does_not_send_git_to_another_repository() {
    let temp_dir = tempfile::tempdir().unwrap();
    let other = temp_dir.path().join("other");
    fs::create_dir(&other).unwrap();
    git(&other, &["init", "-q"]);
    let mut process = interactive(temp_dir.path(), &["demo", "-y"]);
    process.env("GIT_DIR", other.join(".git"));

    let out = finish(&mut process);

    assert_ok(&out);
    assert!(temp_dir.path().join("demo/.git").exists());
    assert_eq!(git(&other, &["status", "--porcelain"]), "");
}
