//! Tests of `forge doctor`.

use super::requirements::bin_dir_with;
use super::*;

/// Runs `forge doctor` with only the programs in `bin_dirs` on `PATH`.
fn doctor(dir: &Path, bin_dirs: &[&tempfile::TempDir]) -> Output {
    let path = std::env::join_paths(bin_dirs.iter().map(|bin_dir| bin_dir.path()))
        .unwrap_or_else(|e| panic!("PATH: {e}"));
    finish(
        Command::new(env!("CARGO_BIN_EXE_forge"))
            .arg("doctor")
            .current_dir(dir)
            .env("PATH", path),
    )
}

#[test]
fn every_requirement_is_listed_with_the_version_found() {
    let temp_dir = tempfile::tempdir().unwrap();
    let git = bin_dir_with("git", "echo git version 2.51.0");
    let cargo = bin_dir_with("cargo", "echo cargo 1.98.1 '(abc 2026-01-01)'");

    let out = doctor(temp_dir.path(), &[&git, &cargo]);

    assert_ok(&out);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "ok: git 2.51.0, needed to start the repository\n\
         ok: cargo 1.98.1, needed to create the Rust project\n"
    );
}

#[test]
fn a_missing_or_old_program_is_a_problem_and_the_run_fails() {
    let temp_dir = tempfile::tempdir().unwrap();
    let git = bin_dir_with("git", "echo git version 2.25.1");

    let out = doctor(temp_dir.path(), &[&git]);

    assert_fails(&out, "2 of 2 requirements are not met");
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        said.contains(
            "problem: git 2.25.1 is too old; 2.28 or newer is needed to start the repository"
        ),
        "{said}"
    );
    assert!(said.contains("problem: cargo not found;"), "{said}");
}
