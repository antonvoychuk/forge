//! Tests of what forge refuses, and that it refuses before writing anything.

use super::*;

#[test]
fn an_existing_target_is_refused_untouched() {
    let temp_dir = tempfile::tempdir().unwrap();
    fs::create_dir(temp_dir.path().join("demo")).unwrap();
    fs::write(temp_dir.path().join("demo/mine.txt"), "").unwrap();

    let out = run(temp_dir.path(), &["demo"]);

    assert_fails(&out, "already exists");
    assert_eq!(files_in(&temp_dir.path().join("demo")), ["mine.txt"]);
}
