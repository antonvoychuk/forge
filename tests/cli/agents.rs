//! Tests of the agent instructions.

use super::*;

/// Runs `forge args -y` with git and the agent instructions left on.
fn run_full(dir: &Path, args: &[&str]) -> Output {
    let mut process = interactive(dir, args);
    process.arg("-y");
    finish(&mut process)
}

fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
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
fn the_instructions_name_the_project_and_state_what_is_particular_to_it() {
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
        "## Language conventions\n\n- Use `PathBuf` and `&Path` for paths, never `String`.\n",
        "## Git\n\n- Use Conventional Commits",
        "## Versioning\n\n- Record every user-visible change in `CHANGELOG.md`",
        "\n  1. Rename `[Unreleased]`",
        "\n  2. Bump the version in `Cargo.toml` and build once so `Cargo.lock` follows.\n",
        "\n  3. Commit, tag `vx.y.z` and push.\n",
    ] {
        assert!(text.contains(expected), "{expected:?} missing from {text}");
    }
    let flat = flat(&text);
    assert!(
        flat.contains("`cargo tree -d` finds duplicate versions"),
        "{text}"
    );
}

#[test]
fn without_a_language_the_instructions_carry_no_language_specific_text() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo"]);

    assert_ok(&out);
    let text = read(&temp_dir.path().join("demo"), "AGENTS.md");
    assert!(text.contains("No language is set up yet"), "{text}");
    assert!(!text.contains("## Language conventions"), "{text}");
    assert!(!text.contains("Rust") && !text.contains("cargo") && !text.contains("Cargo"));
    assert!(text.contains("  2. Bump the version where the project records it.\n"));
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
fn what_the_project_lacks_is_not_mentioned() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(temp_dir.path(), &["demo", "--no-git", "--no-changelog"]);

    assert_ok(&out);
    let text = read(&temp_dir.path().join("demo"), "AGENTS.md");
    assert!(
        !text.contains("## Git\n") && !text.contains("CHANGELOG"),
        "{text}"
    );
    assert!(
        !text.contains("Commit, tag") && !text.contains("with approval"),
        "{text}"
    );
    assert!(text.contains("## Versioning\n"), "{text}");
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

#[test]
fn without_leaves_out_the_modules_named_and_nothing_else() {
    let temp_dir = tempfile::tempdir().unwrap();

    let out = run_full(
        temp_dir.path(),
        &["demo", "--language", "rust", "--without", "git"],
    );

    assert_ok(&out);
    let text = read(&temp_dir.path().join("demo"), "AGENTS.md");
    assert!(!text.contains("## Git\n"), "{text}");
    for kept in [
        "## Project\n",
        "## Language conventions\n",
        "## Versioning\n",
    ] {
        assert!(text.contains(kept), "{kept:?} is missing");
    }
    assert!(!text.contains("\n\n\n"));
}

#[test]
fn the_help_lists_the_modules_with_what_each_covers() {
    let temp_dir = tempfile::tempdir().unwrap();

    for flag in ["-h", "--help"] {
        let out = finish(
            Command::new(env!("CARGO_BIN_EXE_forge"))
                .args(["new", flag])
                .current_dir(temp_dir.path()),
        );

        assert_ok(&out);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(
            text.contains("Modules of the AGENTS.md, for --without:"),
            "{text}"
        );
        let line = text
            .lines()
            .find(|line| line.starts_with("  git "))
            .unwrap_or_else(|| panic!("git missing from {text}"));
        assert!(line.contains("the commit format"), "{line}");
    }
}
