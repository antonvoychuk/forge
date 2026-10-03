//! Tests of the user-level instructions.

use super::*;

/// Runs `forge rules args` with `home` as the user's home directory and no
/// other configuration directory set.
fn rules(home: &Path, args: &[&str]) -> Output {
    finish(
        Command::new(env!("CARGO_BIN_EXE_forge"))
            .arg("rules")
            .args(args)
            .current_dir(home)
            .env("HOME", home)
            .env_remove("CLAUDE_CONFIG_DIR")
            .env_remove("XDG_CONFIG_HOME"),
    )
}

fn claude(home: &Path) -> std::path::PathBuf {
    home.join(".claude/CLAUDE.md")
}

fn opencode(home: &Path) -> std::path::PathBuf {
    home.join(".config/opencode/AGENTS.md")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn without_a_terminal_the_error_names_the_flags_that_answer() {
    let home = tempfile::tempdir().unwrap();

    let out = rules(home.path(), &[]);

    assert_fails(&out, "-y");
    assert!(files_in(home.path()).is_empty());
}

#[test]
fn both_tools_get_the_same_instructions_between_forge_markers() {
    let home = tempfile::tempdir().unwrap();

    let out = rules(home.path(), &["-y"]);

    assert_ok(&out);
    let said = stdout(&out);
    assert!(
        said.contains(&format!("created {}", claude(home.path()).display())),
        "{said}"
    );
    assert!(
        said.contains(&format!("created {}", opencode(home.path()).display())),
        "{said}"
    );
    let text = fs::read_to_string(claude(home.path())).unwrap();
    assert_eq!(text, fs::read_to_string(opencode(home.path())).unwrap());
    assert!(text.starts_with("<!-- forge:begin -->\n"), "{text}");
    assert!(text.ends_with("\n<!-- forge:end -->\n"), "{text}");
    for expected in [
        "\n## Scope\n",
        "\n## Git\n",
        "\n## Honesty\n",
        "IMPORTANT: Run `git commit`",
    ] {
        assert!(text.contains(expected), "{expected:?} missing");
    }
    assert!(
        !text.contains("## Resilience"),
        "an opt-in rule is on by default"
    );
}

#[test]
fn running_again_changes_nothing() {
    let home = tempfile::tempdir().unwrap();
    assert_ok(&rules(home.path(), &["-y"]));
    let before = fs::read_to_string(claude(home.path())).unwrap();

    let out = rules(home.path(), &["-y"]);

    assert_ok(&out);
    assert!(stdout(&out).contains("unchanged"), "{}", stdout(&out));
    assert!(!stdout(&out).contains("updated"));
    assert_eq!(fs::read_to_string(claude(home.path())).unwrap(), before);
}

#[test]
fn print_shows_the_instructions_and_writes_nothing() {
    let home = tempfile::tempdir().unwrap();

    let out = rules(home.path(), &["--print"]);

    assert_ok(&out);
    assert!(stdout(&out).starts_with("<!-- forge:begin -->\n"));
    assert!(stdout(&out).ends_with("<!-- forge:end -->\n"));
    assert!(files_in(home.path()).is_empty());
}

#[test]
fn remove_takes_out_the_block_and_keeps_the_rest() {
    let home = tempfile::tempdir().unwrap();
    assert_ok(&rules(home.path(), &["-y"]));
    let with_notes = format!(
        "my notes\n\n{}",
        fs::read_to_string(claude(home.path())).unwrap()
    );
    fs::write(claude(home.path()), with_notes).unwrap();

    let out = rules(home.path(), &["--remove"]);

    assert_ok(&out);
    assert_eq!(
        fs::read_to_string(claude(home.path())).unwrap(),
        "my notes\n"
    );
    assert!(
        !opencode(home.path()).exists(),
        "a file that held only the block is deleted"
    );
    let again = rules(home.path(), &["--remove"]);
    assert!(
        stdout(&again).contains("nothing to remove"),
        "{}",
        stdout(&again)
    );
}

#[test]
fn with_and_without_choose_the_rules() {
    let home = tempfile::tempdir().unwrap();

    let out = rules(
        home.path(),
        &[
            "--with",
            "resilience",
            "--without",
            "testing",
            "--without",
            "writing",
        ],
    );

    assert_ok(&out);
    let text = fs::read_to_string(claude(home.path())).unwrap();
    assert!(text.contains("\n## Resilience\n"));
    assert!(!text.contains("\n## Testing\n") && !text.contains("\n## Writing\n"));
    assert!(text.contains("\n## Scope\n"));
}

#[test]
fn a_rule_named_by_both_with_and_without_is_refused_and_nothing_is_written() {
    let home = tempfile::tempdir().unwrap();

    let out = rules(
        home.path(),
        &["--with", "resilience", "--without", "resilience"],
    );

    assert_fails(&out, "resilience is named by both --with and --without");
    assert!(files_in(home.path()).is_empty());
}

#[test]
fn a_marker_without_its_pair_is_refused_and_the_file_is_untouched() {
    let home = tempfile::tempdir().unwrap();
    fs::create_dir_all(home.path().join(".claude")).unwrap();
    fs::write(claude(home.path()), "mine\n<!-- forge:begin -->\nhalf\n").unwrap();

    let out = rules(home.path(), &["-y"]);

    assert_fails(&out, "has a forge marker without its pair");
    assert_eq!(
        fs::read_to_string(claude(home.path())).unwrap(),
        "mine\n<!-- forge:begin -->\nhalf\n"
    );
}

#[test]
fn the_configuration_directories_the_tools_use_are_honored() {
    let home = tempfile::tempdir().unwrap();
    let claude_dir = home.path().join("elsewhere");
    let xdg = home.path().join("xdg");

    let out = finish(
        Command::new(env!("CARGO_BIN_EXE_forge"))
            .args(["rules", "-y"])
            .current_dir(home.path())
            .env_remove("HOME")
            .env("CLAUDE_CONFIG_DIR", &claude_dir)
            .env("XDG_CONFIG_HOME", &xdg),
    );

    assert_ok(&out);
    assert!(claude_dir.join("CLAUDE.md").exists());
    assert!(xdg.join("opencode/AGENTS.md").exists());
}

#[test]
fn without_a_home_the_error_says_so() {
    let dir = tempfile::tempdir().unwrap();

    let out = finish(
        Command::new(env!("CARGO_BIN_EXE_forge"))
            .args(["rules", "-y"])
            .current_dir(dir.path())
            .env_remove("HOME")
            .env_remove("CLAUDE_CONFIG_DIR")
            .env_remove("XDG_CONFIG_HOME"),
    );

    assert_fails(&out, "HOME is not set");
    assert!(files_in(dir.path()).is_empty());
}

#[test]
fn help_lists_the_rules_with_what_each_covers() {
    let home = tempfile::tempdir().unwrap();

    for flag in ["-h", "--help"] {
        let out = rules(home.path(), &[flag]);

        assert_ok(&out);
        let text = stdout(&out);
        assert!(!text.contains("possible values") && !text.contains("Possible values"));
        assert_eq!(text.matches("ask-dont-assume").count(), 1, "{text}");
        let line = text
            .lines()
            .find(|line| line.starts_with("  scope "))
            .unwrap_or_else(|| panic!("scope missing from {text}"));
        assert!(
            line.contains("the smallest change that does what was asked"),
            "{line}"
        );
        let opt_in = text
            .lines()
            .skip_while(|line| !line.starts_with("Opt-in rules"))
            .find(|line| line.starts_with("  resilience "))
            .unwrap_or_else(|| panic!("resilience is not listed as opt-in in {text}"));
        assert!(
            opt_in.contains("timeouts, bounded retries and queues, fail fast"),
            "{opt_in}"
        );
        assert!(
            text.lines()
                .take_while(|line| !line.starts_with("Opt-in rules"))
                .any(|line| line.starts_with("  scope ")),
            "scope is not listed as a default in {text}"
        );
        assert!(text.contains("already installed"), "{text}");
        let list = text
            .lines()
            .skip_while(|line| !line.starts_with("Default rules"));
        assert!(list.clone().count() > 3, "{text}");
        assert!(
            list.into_iter().all(|line| line.chars().count() <= 80),
            "{text}"
        );
    }
}

#[test]
fn a_later_run_starts_from_the_rules_already_installed() {
    let home = tempfile::tempdir().unwrap();
    assert_ok(&rules(home.path(), &["--without", "scope"]));

    let again = rules(home.path(), &["-y"]);
    let printed = rules(home.path(), &["--print", "--without", "git"]);

    assert_ok(&again);
    assert!(stdout(&again).contains("unchanged"), "{}", stdout(&again));
    let text = stdout(&printed);
    assert!(!text.contains("\n## Scope\n") && !text.contains("\n## Git\n"));
    assert!(text.contains("\n## Ask, don't assume\n"));
}

#[test]
fn an_opt_in_rule_stays_until_it_is_left_out() {
    let home = tempfile::tempdir().unwrap();
    assert_ok(&rules(home.path(), &["--with", "resilience"]));

    assert_ok(&rules(home.path(), &["-y"]));
    let kept = fs::read_to_string(claude(home.path())).unwrap();
    assert_ok(&rules(home.path(), &["-y", "--without", "resilience"]));
    let dropped = fs::read_to_string(claude(home.path())).unwrap();

    assert!(kept.contains("\n## Resilience\n"));
    assert!(!dropped.contains("\n## Resilience\n"));
}
