//! Tests of what forge refuses, and that it refuses before writing anything.

use super::*;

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
fn an_existing_target_is_refused_untouched() {
    let temp_dir = tempfile::tempdir().unwrap();
    fs::create_dir(temp_dir.path().join("demo")).unwrap();
    fs::write(temp_dir.path().join("demo/mine.txt"), "").unwrap();

    let out = run(temp_dir.path(), &["demo"]);

    assert_fails(&out, "already exists");
    assert_eq!(files_in(&temp_dir.path().join("demo")), ["mine.txt"]);
}
