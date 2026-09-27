//! Tests of the remote and the push.

use super::*;

/// An empty bare repository named `origin.git` in `dir`, and its path.
fn bare_origin(dir: &Path) -> String {
    git(
        dir,
        &["init", "--bare", "--initial-branch=main", "origin.git"],
    );
    dir.join("origin.git").to_string_lossy().into_owned()
}

#[test]
fn push_sends_the_commits_to_the_repository_it_adds_as_origin() {
    let temp_dir = tempfile::tempdir().unwrap();
    let origin = bare_origin(temp_dir.path());

    let out = run_with_git(temp_dir.path(), &["demo", "--remote", &origin, "--push"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        git(&project, &["remote", "get-url", "origin"]).trim(),
        origin
    );
    assert_eq!(
        git(&project, &["rev-parse", "--abbrev-ref", "main@{upstream}"]),
        "origin/main\n"
    );
    assert_eq!(
        git(
            &temp_dir.path().join("origin.git"),
            &["log", "--format=%s", "main"]
        ),
        "chore: add base files\n"
    );
}

#[test]
fn yes_without_push_leaves_the_commits_unpushed() {
    let temp_dir = tempfile::tempdir().unwrap();
    let origin = bare_origin(temp_dir.path());

    let out = run_with_git(temp_dir.path(), &["demo", "--remote", &origin]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        git(&project, &["remote", "get-url", "origin"]).trim(),
        origin
    );
    assert_eq!(
        git(
            &temp_dir.path().join("origin.git"),
            &["rev-list", "--all", "--count"]
        ),
        "0\n"
    );
}

#[test]
fn no_push_adds_the_remote_and_leaves_the_commits_here() {
    let temp_dir = tempfile::tempdir().unwrap();
    let origin = bare_origin(temp_dir.path());

    let out = run_with_git(temp_dir.path(), &["demo", "--remote", &origin, "--no-push"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        git(&project, &["remote", "get-url", "origin"]).trim(),
        origin
    );
    assert_eq!(
        git(
            &temp_dir.path().join("origin.git"),
            &["rev-list", "--all", "--count"]
        ),
        "0\n"
    );
}

#[test]
fn a_push_that_fails_is_an_error_after_the_project_and_its_commits_exist() {
    let temp_dir = tempfile::tempdir().unwrap();
    let missing = temp_dir.path().join("missing.git");

    let out = run_with_git(
        temp_dir.path(),
        &["demo", "--remote", &missing.to_string_lossy(), "--push"],
    );

    assert_fails(&out, "git push");
    assert!(
        stderr(&out).contains("its commits were not pushed"),
        "{}",
        stderr(&out)
    );
    // git's account is several lines, so what forge adds is a line of its own.
    let last = stderr(&out).lines().last().unwrap_or_default().to_string();
    assert!(last.starts_with("the project was created at "), "{last}");
    assert!(
        last.contains("git push --set-upstream origin main"),
        "{last}"
    );
    let project = temp_dir.path().join("demo");
    assert_eq!(
        git(&project, &["log", "--format=%s"]),
        "chore: add base files\n"
    );
}

#[test]
fn a_remote_that_is_not_a_url_is_refused_before_anything_is_written() {
    let temp_dir = tempfile::tempdir().unwrap();

    for url in ["  ", "-oops", "two words"] {
        let out = run_with_git(temp_dir.path(), &["demo", &format!("--remote={url}")]);

        assert_fails(&out, "--remote:");
    }
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn a_relative_remote_is_read_from_where_forge_was_run() {
    let temp_dir = tempfile::tempdir().unwrap();
    bare_origin(temp_dir.path());

    let out = run_with_git(
        temp_dir.path(),
        &["demo", "--remote", "./origin.git", "--push"],
    );

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    let url = git(&project, &["remote", "get-url", "origin"]);
    assert!(Path::new(url.trim()).is_absolute(), "{url}");
    assert_eq!(
        git(
            &temp_dir.path().join("origin.git"),
            &["log", "--format=%s", "main"]
        ),
        "chore: add base files\n"
    );
}

#[test]
fn a_push_with_nothing_committed_warns_instead_of_failing() {
    let temp_dir = tempfile::tempdir().unwrap();
    let origin = bare_origin(temp_dir.path());

    let out = run_with_git(
        temp_dir.path(),
        &[
            "demo",
            "--no-readme",
            "--no-license",
            "--no-changelog",
            "--no-gitignore",
            "--remote",
            &origin,
            "--push",
        ],
    );

    assert_ok(&out);
    assert!(
        stderr(&out).contains("warning: nothing was pushed: no commit was made"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        git(
            &temp_dir.path().join("origin.git"),
            &["rev-list", "--all", "--count"]
        ),
        "0\n"
    );
}

#[test]
fn a_push_says_it_is_under_way_unless_quiet() {
    let temp_dir = tempfile::tempdir().unwrap();
    let other_dir = tempfile::tempdir().unwrap();
    let origin = bare_origin(temp_dir.path());
    let other_origin = bare_origin(other_dir.path());

    let said = run_with_git(temp_dir.path(), &["demo", "--remote", &origin, "--push"]);
    let quiet = run_with_git(
        other_dir.path(),
        &["demo", "--remote", &other_origin, "--push", "-q"],
    );

    assert!(
        stderr(&said).contains("Pushing to origin"),
        "{}",
        stderr(&said)
    );
    assert!(stderr(&quiet).is_empty(), "{}", stderr(&quiet));
}

#[test]
fn the_remote_and_the_manifest_repository_can_differ() {
    let temp_dir = tempfile::tempdir().unwrap();
    let origin = bare_origin(temp_dir.path());

    let out = run_with_git(
        temp_dir.path(),
        &[
            "demo",
            "--language",
            "rust",
            "--no-readme",
            "--remote",
            &origin,
            "--repository",
            "https://example.com/demo.git",
        ],
    );

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        git(&project, &["remote", "get-url", "origin"]).trim(),
        origin
    );
    let manifest = read(&project, "Cargo.toml");
    assert!(
        manifest.contains("repository = \"https://example.com/demo.git\""),
        "{manifest}"
    );
}
