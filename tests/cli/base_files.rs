//! Tests of the files a run creates and the flags that choose them.

use super::*;

#[test]
fn a_default_run_creates_the_four_files_under_the_name() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        files_in(&project),
        [".gitignore", "CHANGELOG.md", "LICENSE", "README.md"]
    );
    assert_eq!(
        read(&project, "README.md"),
        "# demo\n\n## License\n\nMIT. See [LICENSE](LICENSE).\n"
    );
    let license = read(&project, "LICENSE");
    let year = license
        .lines()
        .nth(2)
        .and_then(|line| line.strip_prefix("Copyright (c) "))
        .and_then(|rest| rest.strip_suffix(" Test Holder"));
    assert!(
        year.is_some_and(|y| y.len() == 4 && y.chars().all(|c| c.is_ascii_digit())),
        "{license}"
    );
}

#[test]
fn each_no_flag_leaves_out_exactly_its_own_file() {
    let all = [".gitignore", "CHANGELOG.md", "LICENSE", "README.md"];
    for (flag, file) in [
        ("--no-readme", "README.md"),
        ("--no-license", "LICENSE"),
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
fn the_readme_has_a_license_section_only_when_the_license_is_written() {
    let temp_dir = tempfile::tempdir().unwrap();

    assert_ok(&run(temp_dir.path(), &["with"]));
    assert_ok(&run(temp_dir.path(), &["without", "--no-license"]));

    let with = read(&temp_dir.path().join("with"), "README.md");
    assert!(
        with.ends_with("\n## License\n\nMIT. See [LICENSE](LICENSE).\n"),
        "{with}"
    );
    assert_eq!(
        read(&temp_dir.path().join("without"), "README.md"),
        "# without\n"
    );
}

#[test]
fn holder_names_the_license_holder_instead_of_git() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo", "--holder", " Ada Lovelace "]);

    assert_ok(&out);
    let license = read(&temp_dir.path().join("demo"), "LICENSE");
    assert!(license.contains(" Ada Lovelace\n"), "{license}");
    assert!(!license.contains("Test Holder"), "{license}");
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
        "# demo\n\nCounts widgets.\n\n## License\n\nMIT. See [LICENSE](LICENSE).\n"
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
