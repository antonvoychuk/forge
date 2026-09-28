//! Tests of the Rust scaffold.

use super::*;

const RUST_FILES: [&str; 10] = [
    ".github",
    ".gitignore",
    "CHANGELOG.md",
    "Cargo.lock",
    "Cargo.toml",
    "LICENSE",
    "README.md",
    "clippy.toml",
    "rust-toolchain.toml",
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
        "\n[lints.rust]\nunsafe_code = \"forbid\"\n",
        "\n[lints.clippy]\nunwrap_used = \"warn\"\n",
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
fn the_readme_and_gitignore_gain_the_languages_parts() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo", "--language", "rust"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        read(&project, "README.md"),
        "# demo\n\n## Building\n\n```sh\ncargo run # build and run\n\
         cargo test --workspace # run the test suite\n\
         cargo clippy --workspace --all-targets -- -D warnings # lint\n\
         cargo fmt --all -- --check # check formatting\n```\n\n\
         ## License\n\nMIT. See [LICENSE](LICENSE).\n"
    );
    assert!(read(&project, ".gitignore").ends_with("\n\n# Rust\n/target/\nrustc-ice-*.txt\n"));
}

#[test]
fn the_workflow_runs_the_checks_but_not_the_run_command() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo", "--language", "rust"]);

    assert_ok(&out);
    let workflow = read(&temp_dir.path().join("demo"), ".github/workflows/ci.yml");
    for step in [
        "- run: rustup toolchain install\n",
        "- run: cargo fetch --locked\n",
        "- run: cargo test --workspace\n",
        "- run: cargo clippy --workspace --all-targets -- -D warnings\n",
        "- run: cargo fmt --all -- --check\n",
    ] {
        assert!(workflow.contains(step), "{step:?} missing from {workflow}");
    }
    assert!(!workflow.contains("cargo run"), "{workflow}");
}

#[test]
fn no_ci_leaves_the_workflow_out() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["demo", "--language", "rust", "--no-ci"]);

    assert_ok(&out);
    assert!(!temp_dir.path().join("demo/.github").exists());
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
fn without_a_readme_or_gitignore_only_the_ignore_lines_are_still_written() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(
        temp_dir.path(),
        &[
            "demo",
            "--language",
            "rust",
            "--no-readme",
            "--no-gitignore",
        ],
    );

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert!(!project.join("README.md").exists());
    assert_eq!(
        read(&project, ".gitignore"),
        "# Rust\n/target/\nrustc-ice-*.txt\n"
    );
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
        ".github/workflows/ci.yml\n.gitignore\nCargo.lock\nCargo.toml\nREADME.md\n\
         clippy.toml\nrust-toolchain.toml\nsrc/main.rs\n"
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
fn a_name_cargo_rejects_is_refused_before_anything_is_written() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(temp_dir.path(), &["1st", "--language", "rust"]);

    assert_fails(&out, "cargo init: failed");
    assert!(
        !stderr(&out).contains("Creating binary"),
        "{}",
        stderr(&out)
    );
    assert!(files_in(temp_dir.path()).is_empty());
}

#[test]
fn a_target_inside_a_cargo_workspace_is_refused_and_the_workspace_left_alone() {
    let temp_dir = tempfile::tempdir().unwrap();
    let manifest = "[workspace]\nmembers = []\n";
    fs::write(temp_dir.path().join("Cargo.toml"), manifest).unwrap();

    let out = run(temp_dir.path(), &["member", "--language", "rust"]);

    assert_fails(&out, "inside a cargo workspace");
    assert_eq!(files_in(temp_dir.path()), ["Cargo.toml"]);
    assert_eq!(read(temp_dir.path(), "Cargo.toml"), manifest);
}

#[test]
fn a_package_that_is_not_a_workspace_may_hold_the_project() {
    let temp_dir = tempfile::tempdir().unwrap();
    let manifest = "[package]\nname = \"outer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    fs::write(temp_dir.path().join("Cargo.toml"), manifest).unwrap();
    fs::create_dir(temp_dir.path().join("src")).unwrap();
    fs::write(temp_dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();

    let out = run(temp_dir.path(), &["inner", "--language", "rust"]);

    assert_ok(&out);
    assert_eq!(read(temp_dir.path(), "Cargo.toml"), manifest);
}

#[test]
fn the_scratch_directory_is_removed() {
    let temp_dir = tempfile::tempdir().unwrap();
    let scratch_parent = tempfile::tempdir().unwrap();
    let mut process = command(temp_dir.path(), &["demo", "--language", "rust"]);
    process.env("TMPDIR", scratch_parent.path());

    let out = finish(&mut process);

    assert_ok(&out);
    assert!(files_in(scratch_parent.path()).is_empty());
}

#[test]
fn without_a_license_the_building_section_goes_at_the_end_of_the_readme() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run(
        temp_dir.path(),
        &["demo", "--language", "rust", "--no-license"],
    );

    assert_ok(&out);
    assert_eq!(
        read(&temp_dir.path().join("demo"), "README.md"),
        "# demo\n\n## Building\n\n```sh\ncargo run # build and run\n\
         cargo test --workspace # run the test suite\n\
         cargo clippy --workspace --all-targets -- -D warnings # lint\n\
         cargo fmt --all -- --check # check formatting\n```\n"
    );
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
