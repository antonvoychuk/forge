//! Tests of what forge refuses, and that it refuses before writing anything.

use super::*;

#[test]
fn a_missing_or_blank_git_name_is_refused_before_anything_is_written() {
    let temp_dir = tempfile::tempdir().unwrap();

    let missing = finish(command(temp_dir.path(), &["demo"]).env_remove("GIT_CONFIG_COUNT"));
    let blank = finish(command(temp_dir.path(), &["demo"]).env("GIT_CONFIG_VALUE_0", "  "));

    assert_fails(&missing, "no name configured in git");
    assert_fails(&blank, "no name configured in git");
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn a_blank_holder_is_refused_before_anything_is_written() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo", "--holder", "  "]);

    assert_fails(&out, "--holder: the holder can't be blank");
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn a_description_of_more_than_one_line_is_refused_before_anything_is_written() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo", "--description", "one\ntwo"]);

    assert_fails(
        &out,
        "--description: the description must be one line of plain text",
    );
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn a_git_name_that_cannot_go_in_the_license_is_refused() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let temp_dir = tempfile::tempdir().unwrap();

    for (name, message) in [
        (OsString::from("Test\nHolder"), "control character"),
        (OsString::from_vec(vec![0xff, 0xfe]), "not valid UTF-8"),
    ] {
        let out = finish(command(temp_dir.path(), &["demo"]).env("GIT_CONFIG_VALUE_0", name));

        assert_fails(&out, message);
    }
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn an_existing_target_is_refused_untouched() {
    let temp_dir = tempfile::tempdir().unwrap();
    fs::create_dir(temp_dir.path().join("demo")).unwrap();
    fs::write(temp_dir.path().join("demo/mine.txt"), "").unwrap();

    let out = run(temp_dir.path(), &["demo"]);

    assert_fails(&out, "already exists");
    assert_eq!(files_in(&temp_dir.path().join("demo")), ["mine.txt"]);
}
