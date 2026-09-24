//! Tests of the repository and its commits.

use super::*;

#[test]
fn a_default_run_commits_the_files_on_main() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(git(&project, &["branch", "--show-current"]), "main\n");
    assert_eq!(
        git(&project, &["log", "--format=%s|%an <%ae>"]),
        "chore: add base files|Test Holder <holder@example.com>\n"
    );
    assert_eq!(
        git(&project, &["ls-tree", "--name-only", "HEAD"]),
        ".gitignore\nCHANGELOG.md\nLICENSE\nREADME.md\n"
    );
    assert_eq!(git(&project, &["status", "--porcelain"]), "");
}

#[test]
fn no_commit_starts_the_repository_and_stops() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo", "--no-commit"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(git(&project, &["branch", "--show-current"]), "main\n");
    assert_eq!(git(&project, &["rev-list", "--all", "--count"]), "0\n");
}

#[test]
fn no_git_leaves_git_out_altogether() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo", "--no-git"]);

    assert_ok(&out);
    assert!(!temp_dir.path().join("demo/.git").exists());
}

#[test]
fn with_no_files_there_is_a_repository_and_nothing_to_commit() {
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
    let project = temp_dir.path().join("demo");
    assert_eq!(files_in(&project), [".git"]);
    assert_eq!(git(&project, &["rev-list", "--all", "--count"]), "0\n");
}

#[test]
fn a_commit_git_refuses_is_an_error_naming_the_git_command() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mut process = interactive(temp_dir.path(), &["demo", "-y"]);
    process
        .env("GIT_CONFIG_COUNT", "2")
        .env("GIT_CONFIG_KEY_1", "user.useConfigOnly")
        .env("GIT_CONFIG_VALUE_1", "true");

    let out = finish(&mut process);

    assert_fails(&out, "git commit: failed");
    assert!(stderr(&out).contains("the incomplete project was left at"));
    assert!(temp_dir.path().join("demo/README.md").exists());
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
    assert_eq!(
        git(&temp_dir.path().join("demo"), &["log", "--format=%s"]),
        "chore: add base files\n"
    );
    assert_eq!(git(&other, &["rev-list", "--all", "--count"]), "0\n");
}

#[test]
fn a_file_the_users_global_gitignore_hides_is_still_committed() {
    let temp_dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temporary directory: {e}"));
    let root = temp_dir.path().to_path_buf();
    let ignore = root.join("ignore");
    let config = root.join("gitconfig");
    fs::write(&ignore, "README.md\n").unwrap_or_else(|e| panic!("{}: {e}", ignore.display()));
    fs::write(
        &config,
        format!("[core]\n\texcludesFile = {}\n", ignore.display()),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", config.display()));
    let work = root.join("work");
    fs::create_dir(&work).unwrap_or_else(|e| panic!("{}: {e}", work.display()));
    let mut process = interactive(&work, &["demo", "-y"]);
    process.env("GIT_CONFIG_GLOBAL", &config);

    let out = finish(&mut process);

    assert_ok(&out);
    let project = work.join("demo");
    assert_eq!(git(&project, &["status", "--porcelain"]), "");
    assert!(git(&project, &["ls-tree", "--name-only", "HEAD"]).contains("README.md"));
}
