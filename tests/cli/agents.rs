//! Tests of the agent instructions.

use super::*;

/// Runs `forge args -y` with git and the agent instructions left on.
fn run_full(dir: &Path, args: &[&str]) -> Output {
    let mut process = interactive(dir, args);
    process.arg("-y");
    finish(&mut process)
}

#[test]
fn the_instructions_are_a_third_commit_with_a_claude_file_and_the_local_settings_ignored() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo", "--language", "rust"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert_eq!(
        git(&project, &["log", "--format=%B"]),
        "chore: add agent instructions\n\n\
         Project-specific conventions, so a coding agent isn't left guessing\n\
         them.\n\n\
         chore: add rust scaffold\n\nA Cargo project ready to build, lint and test.\n\n\
         chore: add base files\n\nThe starting point every new repository needs.\n\n"
    );
    assert_eq!(
        git(&project, &["show", "--name-only", "--format=", "HEAD"]),
        ".gitignore\nAGENTS.md\nCLAUDE.md\n"
    );
    assert_eq!(read(&project, "CLAUDE.md"), "@AGENTS.md\n");
    assert!(read(&project, ".gitignore").ends_with(
        "\n# Local agent settings (Claude Code saves approvals here)\n.claude/settings.local.json\n"
    ));
    assert_eq!(git(&project, &["status", "--porcelain"]), "");
}

#[test]
fn the_instructions_name_the_project_and_its_commands() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo", "--language", "rust"]);

    assert_ok(&out);
    let text = read(&temp_dir.path().join("demo"), "AGENTS.md");
    assert!(text.starts_with("# demo\n\n"), "{text}");
    for expected in [
        "Language: Rust (cargo). Run the project with `cargo run`.\n",
        "These checks must pass before a change is done. CI runs the same ones:\n",
        "cargo test --workspace # run the test suite\n",
        "cargo clippy --workspace --all-targets -- -D warnings # lint\n",
        "cargo fmt --all -- --check # check formatting\n```\n",
    ] {
        assert!(text.contains(expected), "{expected:?} missing from {text}");
    }
}

#[test]
fn without_a_language_the_instructions_carry_no_language_specific_text() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo"]);

    assert_ok(&out);
    let text = read(&temp_dir.path().join("demo"), "AGENTS.md");
    assert!(text.contains("No language is set up yet"), "{text}");
    assert!(!text.contains("Rust") && !text.contains("cargo") && !text.contains("Cargo"));
}

#[test]
fn without_a_workflow_the_instructions_do_not_claim_one() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo", "--language", "rust", "--no-ci"]);

    assert_ok(&out);
    let text = read(&temp_dir.path().join("demo"), "AGENTS.md");
    assert!(
        text.contains("must pass before a change is done:\n"),
        "{text}"
    );
    assert!(!text.contains("CI runs the same ones"));
}

#[test]
fn no_agents_leaves_the_files_and_their_ignore_line_out() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo", "--no-agents"]);

    assert_ok(&out);
    let project = temp_dir.path().join("demo");
    assert!(!project.join("AGENTS.md").exists() && !project.join("CLAUDE.md").exists());
    assert!(!read(&project, ".gitignore").contains(".claude"));
}

#[test]
fn without_a_gitignore_the_local_settings_are_still_ignored() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo", "--no-gitignore"]);

    assert_ok(&out);
    assert_eq!(
        read(&temp_dir.path().join("demo"), ".gitignore"),
        "# Local agent settings (Claude Code saves approvals here)\n.claude/settings.local.json\n"
    );
}

#[test]
fn without_a_terminal_the_agents_prompt_names_the_flags_that_answer() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = finish(&mut interactive(
        temp_dir.path(),
        &[
            "demo",
            "--dir",
            "demo",
            "--no-license",
            "--no-readme",
            "--no-language",
            "--no-git",
        ],
    ));

    assert_fails(&out, "--no-agents");
    assert!(files_in(temp_dir.path()).is_empty());
}
