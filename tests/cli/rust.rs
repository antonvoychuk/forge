//! Tests of the Rust scaffold.

use super::*;

const RUST_FILES: [&str; 7] = [
    ".gitignore",
    "CHANGELOG.md",
    "Cargo.lock",
    "Cargo.toml",
    "LICENSE",
    "README.md",
    "src",
];

#[test]
fn a_rust_scaffold_comes_on_top_of_the_base_files() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo", "--language", "rust"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(files_in(&project), RUST_FILES);
    let manifest = read(&project, "Cargo.toml");
    for expected in [
        "name = \"demo\"\n",
        "\nversion = \"0.0.0\"\n",
        "\nlicense = \"MIT\"\n\n[dependencies]",
    ] {
        assert!(
            manifest.contains(expected),
            "{expected:?} missing from {manifest}"
        );
    }
    assert!(read(&project, "src/main.rs").starts_with("//! The demo binary.\n\n"));
    assert!(read(&project, "Cargo.lock").contains("name = \"demo\""));
}

#[test]
fn without_a_license_the_manifest_names_none() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(
        temp_dir.path(),
        &["demo", "--language", "rust", "--no-license"],
    );

    assert_ok(&out);
    let manifest = read(&temp_dir.path().join("demo"), "Cargo.toml");
    assert!(!manifest.contains("\n\n\n"), "{manifest}");
    assert!(!manifest.contains("license"), "{manifest}");
}

#[test]
fn the_scaffold_is_its_own_commit_after_the_base_files() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_with_git(temp_dir.path(), &["demo", "--language", "rust"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        git(&project, &["log", "--format=%s"]),
        "chore: add rust scaffold\nchore: add base files\n"
    );
    assert_eq!(
        git(&project, &["show", "--name-only", "--format=", "HEAD"]),
        "Cargo.lock\nCargo.toml\nsrc/main.rs\n"
    );
    assert_eq!(git(&project, &["status", "--porcelain"]), "");
}

#[test]
fn the_generated_project_passes_its_own_checks() {
    let temp_dir = tempfile::tempdir().unwrap();
    assert_ok(&run(temp_dir.path(), &["demo", "--language", "rust"]));
    let project = temp_dir.path().join("demo");

    for args in [
        &["test", "--locked"][..],
        &[
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        &["fmt", "--all", "--", "--check"],
    ] {
        let out = Command::new("cargo")
            .args(args)
            .current_dir(&project)
            .output()
            .unwrap_or_else(|e| panic!("failed to run cargo: {e}"));
        assert!(out.status.success(), "cargo {args:?}: {}", stderr(&out));
    }
}

#[test]
fn the_description_and_the_repository_go_into_the_manifest() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(
        temp_dir.path(),
        &[
            "demo",
            "--language",
            "rust",
            "--no-readme",
            "--description",
            "Counts \"widgets\".",
            "--repository",
            "https://example.com/demo.git",
        ],
    );

    assert_ok(&out);
    let manifest = read(&temp_dir.path().join("demo"), "Cargo.toml");
    assert!(
        manifest.contains(
            "\ndescription = \"Counts \\\"widgets\\\".\"\n\
             license = \"MIT\"\nrepository = \"https://example.com/demo.git\"\n\n[dependencies]"
        ),
        "{manifest}"
    );
}
