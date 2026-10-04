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
    let mut process = interactive(temp_dir.path(), &["demo", "-y", "--no-agents"]);
    process.env("GIT_DIR", other.join(".git"));

    let out = finish(&mut process);

    assert_ok(&out);
    assert_eq!(
        git(&temp_dir.path().join("demo"), &["log", "--format=%s"]),
        "chore: add base files\n"
    );
    assert_eq!(git(&other, &["rev-list", "--all", "--count"]), "0\n");
}

/// Runs forge in a directory where git names the user "Work Name", but only
/// inside a repository there; anywhere else the name is "Holder Name".
fn in_a_work_directory(args: &[&str]) -> (tempfile::TempDir, Output) {
    let temp_dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temporary directory: {e}"));
    let root = temp_dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("{}: {e}", temp_dir.path().display()));
    let work = root.join("work");
    let work_config = root.join("work.gitconfig");
    let config = format!(
        "[user]\n\tname = Holder Name\n\temail = holder@example.com\n\
         [includeIf \"gitdir:{}/\"]\n\tpath = {}\n",
        work.display(),
        work_config.display()
    );
    for (path, text) in [
        (root.join("gitconfig"), config.as_str()),
        (work_config, "[user]\n\tname = Work Name\n"),
    ] {
        fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
    fs::create_dir(&work).unwrap_or_else(|e| panic!("{}: {e}", work.display()));
    let mut process = interactive(&work, args);
    process
        .env_remove("GIT_CONFIG_COUNT")
        .env("GIT_CONFIG_GLOBAL", root.join("gitconfig"));
    let out = finish(&mut process);
    (temp_dir, out)
}

#[test]
fn a_holder_the_commits_do_not_carry_is_warned_about() {
    let (temp_dir, out) = in_a_work_directory(&["demo", "-y", "--no-agents"]);

    assert_ok(&out);
    assert!(
        stderr(&out).contains(
            "forge: warning: the LICENSE holder is \"Holder Name\", but commits in the new \
             repository are made as \"Work Name\""
        ),
        "{}",
        stderr(&out)
    );
    let project = temp_dir.path().join("work/demo");
    assert!(read(&project, "LICENSE").contains("Holder Name"));
    assert_eq!(git(&project, &["log", "--format=%an"]), "Work Name\n");
}

#[test]
fn a_single_commit_is_warned_about_too() {
    let (_temp_dir, out) = in_a_work_directory(&[
        "demo",
        "-y",
        "--no-agents",
        "--language",
        "rust",
        "--single-commit",
    ]);

    assert_ok(&out);
    assert!(
        stderr(&out).contains("forge: warning: the LICENSE holder is"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn no_warning_without_commits_or_a_license() {
    for args in [
        &["demo", "-y", "--no-commit"][..],
        &["demo", "-y", "--no-license"],
        &["demo", "-y", "--no-git"],
    ] {
        let (_temp_dir, out) = in_a_work_directory(args);

        assert_ok(&out);
        assert!(
            !stderr(&out).contains("warning"),
            "{args:?}: {}",
            stderr(&out)
        );
    }
}

#[test]
fn an_explicit_holder_is_not_warned_about() {
    let (_temp_dir, out) = in_a_work_directory(&["demo", "-y", "--holder", "Ada"]);

    assert_ok(&out);
    assert_eq!(stderr(&out), "");
}

#[test]
fn quiet_leaves_out_the_warning_too() {
    let (_temp_dir, out) = in_a_work_directory(&["demo", "-y", "-q"]);

    assert_ok(&out);
    assert_eq!(stderr(&out), "");
}

#[test]
fn no_warning_when_the_names_agree() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo"]);

    assert_ok(&out);
    assert_eq!(stderr(&out), "");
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
    let mut process = interactive(&work, &["demo", "-y", "--no-agents"]);
    process.env("GIT_CONFIG_GLOBAL", &config);

    let out = finish(&mut process);

    assert_ok(&out);
    let project = work.join("demo");
    assert_eq!(git(&project, &["status", "--porcelain"]), "");
    assert!(git(&project, &["ls-tree", "--name-only", "HEAD"]).contains("README.md"));
}
