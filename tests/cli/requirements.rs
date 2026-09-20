//! Tests of the programs forge needs, using stand-ins on `PATH`.

use super::*;

#[test]
fn without_a_license_git_is_not_needed() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = finish(
        command(temp_dir.path(), &["demo", "--no-license"])
            .env("PATH", temp_dir.path().join("no-such-dir")),
    );

    assert_ok(&out);
}

#[test]
fn a_missing_git_leaves_no_holder_to_use() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = temp_dir.path().join("bin");
    fs::create_dir(&bin_dir).unwrap();

    let out = finish(command(temp_dir.path(), &["demo"]).env("PATH", bin_dir));

    assert_fails(&out, "no name configured in git");
    assert!(stderr(&out).contains("--holder"));
    assert!(!temp_dir.path().join("demo").exists());
}

#[test]
fn a_given_holder_needs_no_git() {
    let temp_dir = tempfile::tempdir().unwrap();
    let bin_dir = temp_dir.path().join("bin");
    fs::create_dir(&bin_dir).unwrap();

    let out = finish(command(temp_dir.path(), &["demo", "--holder", "Ada"]).env("PATH", bin_dir));

    assert_ok(&out);
    assert!(read(&temp_dir.path().join("demo"), "LICENSE").contains(" Ada\n"));
}
