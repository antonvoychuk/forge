//! Tests of the files a run creates and the flags that choose them.

use super::*;

#[test]
fn a_default_run_creates_the_three_files_under_the_name() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        files_in(&project),
        [".gitignore", "CHANGELOG.md", "README.md"]
    );
    assert_eq!(read(&project, "README.md"), "# demo\n");
}

#[test]
fn each_no_flag_leaves_out_exactly_its_own_file() {
    let all = [".gitignore", "CHANGELOG.md", "README.md"];
    for (flag, file) in [
        ("--no-readme", "README.md"),
        ("--no-changelog", "CHANGELOG.md"),
        ("--no-gitignore", ".gitignore"),
    ] {
        let temp_dir = tempfile::tempdir().unwrap();

        let out = run(temp_dir.path(), &["demo", flag]);

        assert_ok(&out);
        let expected: Vec<&str> = all.into_iter().filter(|f| *f != file).collect();
        assert_eq!(files_in(&temp_dir.path().join("demo")), expected, "{flag}");
    }
}

#[test]
fn dir_chooses_where_the_project_goes_and_the_name_stays_the_title() {
    let temp_dir = tempfile::tempdir().unwrap();

    // The `..` after a directory that doesn't exist must not create it.
    let out = run(temp_dir.path(), &["demo", "--dir", "missing/../kept"]);

    assert_ok(&out);
    assert_eq!(files_in(temp_dir.path()), ["kept"]);
    assert!(read(&temp_dir.path().join("kept"), "README.md").starts_with("# demo\n"));
}

#[test]
fn description_goes_under_the_title() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(
        temp_dir.path(),
        &["demo", "--description", " Counts widgets. "],
    );

    assert_ok(&out);
    assert_eq!(
        read(&temp_dir.path().join("demo"), "README.md"),
        "# demo\n\nCounts widgets.\n"
    );
}

#[test]
fn a_blank_description_is_the_same_as_none() {
    let temp_dir = tempfile::tempdir().unwrap();

    assert_ok(&run(
        temp_dir.path(),
        &["demo", "--dir", "a", "--description", "  "],
    ));
    assert_ok(&run(temp_dir.path(), &["demo", "--dir", "b"]));

    assert_eq!(
        read(&temp_dir.path().join("a"), "README.md"),
        read(&temp_dir.path().join("b"), "README.md")
    );
}
