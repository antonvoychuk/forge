//! Tests of what a run says: by default, with `-v` and with `-q`.

use super::*;

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn a_run_says_where_the_project_is() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        stdout(&out),
        format!("Generated demo at {}\n", project.display())
    );
}

#[test]
fn verbose_says_what_each_part_wrote_and_committed_and_whether_it_pushed() {
    let temp_dir = tempfile::tempdir().unwrap();
    git(
        temp_dir.path(),
        &["init", "--bare", "--initial-branch=main", "origin.git"],
    );
    let origin = temp_dir.path().join("origin.git");

    let out = run_with_git(
        temp_dir.path(),
        &[
            "demo",
            "-v",
            "--remote",
            &origin.to_string_lossy(),
            "--push",
        ],
    );

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        stdout(&out),
        format!(
            "base files\n  wrote .gitignore, CHANGELOG.md, LICENSE, README.md\n  \
             committed \"chore: add base files\"\npushed to origin\nGenerated demo at {}\n",
            project.display()
        )
    );
}

#[test]
fn verbose_without_git_leaves_out_the_commit() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(
        temp_dir.path(),
        &["demo", "-v", "--no-license", "--no-changelog"],
    );

    assert_ok(&out);
    assert!(
        stdout(&out).starts_with("base files\n  wrote .gitignore, README.md\nGenerated demo"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn quiet_prints_nothing_when_the_run_works() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo", "-q"]);

    assert_ok(&out);
    assert_eq!(stdout(&out), "");
    assert_eq!(stderr(&out), "");
}
