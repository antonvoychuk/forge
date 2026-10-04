//! Interactive mode: what forge prompts for when the arguments leave it open.

use std::io::IsTerminal;
use std::thread;

use dialoguer::console::{Term, colors_enabled_stderr};
use dialoguer::theme::{ColorfulTheme, SimpleTheme, Theme};
use dialoguer::{Confirm, Input, MultiSelect, Select};
use signal_hook::consts::SIGINT;
use signal_hook::iterator::Signals;

use crate::agent::Module;
use crate::base::{self, Piece};
use crate::error::plain;
use crate::git::{self, Setup};
use crate::language::{self, Language};
use crate::rules::Rule;

/// A prompt reads raw bytes, so the terminal's own Ctrl+C handling is off; it
/// notices Ctrl+C itself and raises SIGINT again, which would otherwise kill
/// forge before a prompt gets to show the cursor it hid. Catching SIGINT here
/// shows it first, then exits the way an uncaught one normally would.
pub fn restore_cursor_on_ctrl_c() -> Result<(), std::io::Error> {
    let mut signals = Signals::new([SIGINT])?;
    thread::spawn(move || {
        signals.forever().next();
        exit_after_ctrl_c();
    });
    Ok(())
}

/// Shows the cursor a prompt hid and exits the way an uncaught SIGINT would.
fn exit_after_ctrl_c() -> ! {
    let _ = Term::stdout().show_cursor();
    std::process::exit(130);
}

/// The colourful theme marks a list's active row by colour only, so without
/// colour the plain theme is used.
fn theme() -> Box<dyn Theme> {
    if colors_enabled_stderr() {
        Box::new(ColorfulTheme::default())
    } else {
        Box::new(SimpleTheme)
    }
}

/// Prompts need a terminal; `instead` says how to answer without one.
fn require_terminal(instead: &str) -> Result<(), String> {
    if std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
        return Ok(());
    }
    Err(format!("not a terminal, so forge can't prompt: {instead}"))
}

/// A prompt that could not read an answer. Ctrl+C is not a failure to read:
/// the prompt returns it as an interruption at the same time as it raises the
/// signal that `restore_cursor_on_ctrl_c` waits for, so which of the two ends
/// the run first is a race, and both end it the same way.
fn failed(label: &str, e: dialoguer::Error) -> String {
    let dialoguer::Error::IO(io) = &e;
    if io.kind() == std::io::ErrorKind::Interrupted {
        exit_after_ctrl_c();
    }
    format!("{label}: couldn't read an answer ({})", plain(io))
}

fn summary(piece: Piece) -> &'static str {
    match piece {
        Piece::Readme => "title and a License section",
        Piece::License => "MIT license",
        Piece::Changelog => "Keep a Changelog format",
        Piece::Gitignore => "editor, OS and .env files",
    }
}

/// Prompts for the project name until `check` accepts it. `None` means the
/// user backed out; the same holds for every prompt below.
pub fn name(check: impl Fn(&str) -> Result<(), String>) -> Result<Option<String>, String> {
    require_terminal("pass the project name as an argument")?;
    let label = "Project name";
    let answer = Input::<String>::with_theme(&*theme())
        .with_prompt(label)
        // The summary shows the answer.
        .report(false)
        .validate_with(|input: &String| check(input))
        .interact_text();
    match answer {
        Ok(name) => Ok(Some(name)),
        Err(e) => Err(failed(label, e)),
    }
}

/// A checklist of `items`, of which those marked in `defaults` start checked:
/// the indexes chosen, or `None` if the user backed out.
fn checklist(
    label: &str,
    items: &[String],
    defaults: &[bool],
) -> Result<Option<Vec<usize>>, String> {
    MultiSelect::with_theme(&*theme())
        .with_prompt(label)
        .items(items)
        .defaults(defaults)
        .report(false)
        .interact_opt()
        .map_err(|e| failed(label, e))
}

/// The directory to create, starting from `suggestion`; `check` says why one
/// can't be used.
pub fn directory(
    suggestion: &str,
    check: impl Fn(&str) -> Result<(), String>,
) -> Result<Option<String>, String> {
    require_terminal("pass --dir, or -y to create the suggested directory")?;
    let label = "Directory";
    let answer = Input::<String>::with_theme(&*theme())
        .with_prompt(label)
        .with_initial_text(suggestion)
        .report(false)
        .validate_with(|input: &String| check(input.trim()))
        .interact_text();
    match answer {
        Ok(text) => Ok(Some(text.trim().to_string())),
        Err(e) => Err(failed(label, e)),
    }
}

/// Which pieces to write; all start checked.
pub fn pieces() -> Result<Option<Vec<Piece>>, String> {
    require_terminal(
        "pass -y to take every file, or --no-readme, --no-license, --no-changelog \
         or --no-gitignore to leave one out",
    )?;
    let label = "Files to create (space to toggle, enter to confirm)";
    let items: Vec<String> = Piece::ALL
        .iter()
        .map(|piece| format!("{}: {}", piece.file().display(), summary(*piece)))
        .collect();
    let chosen = checklist(label, &items, &[true; Piece::ALL.len()])?;
    Ok(chosen.map(|chosen| chosen.into_iter().map(|index| Piece::ALL[index]).collect()))
}

/// A one-line description; `None` when nothing is typed.
pub fn description() -> Result<Option<String>, String> {
    require_terminal("pass --description, or -y to leave it out")?;
    let label = "Description (enter to skip)";
    let answer = Input::<String>::with_theme(&*theme())
        .with_prompt(label)
        .allow_empty(true)
        .report(false)
        .validate_with(|input: &String| base::clean_description(input).map(|_| ()))
        .interact_text();
    match answer {
        Ok(text) => Ok(Some(text.trim().to_string()).filter(|text| !text.is_empty())),
        Err(e) => Err(failed(label, e)),
    }
}

/// The LICENSE holder, starting from `suggestion`.
pub fn holder(suggestion: Option<&str>) -> Result<Option<String>, String> {
    require_terminal("pass --holder, or -y to use git's user.name as the LICENSE holder")?;
    let label = "LICENSE holder";
    let theme = theme();
    let prompt = Input::<String>::with_theme(&*theme)
        .with_prompt(label)
        .report(false)
        .validate_with(|input: &String| base::check_holder(input));
    let prompt = match suggestion {
        Some(name) => prompt.with_initial_text(name),
        None => prompt,
    };
    match prompt.interact_text() {
        Ok(holder) => Ok(Some(holder.trim().to_string())),
        Err(e) => Err(failed(label, e)),
    }
}

/// A URL, or `None` when nothing is typed.
fn optional_url(label: &str, instead: &str) -> Result<Option<String>, String> {
    require_terminal(instead)?;
    let answer = Input::<String>::with_theme(&*theme())
        .with_prompt(label)
        .allow_empty(true)
        .report(false)
        .validate_with(|input: &String| {
            if input.trim().is_empty() {
                return Ok(());
            }
            git::check_url(input.trim())
        })
        .interact_text();
    match answer {
        Ok(text) => Ok(Some(text.trim().to_string()).filter(|text| !text.is_empty())),
        Err(e) => Err(failed(label, e)),
    }
}

/// The URL of the repository named in the manifest; `None` when nothing is
/// typed.
pub fn repository() -> Result<Option<String>, String> {
    optional_url(
        "Repository URL, for the manifest (enter to skip)",
        "pass --repository, or -y to leave it out",
    )
}

/// The URL of the remote the commits are pushed to; `None` when nothing is
/// typed.
pub fn remote() -> Result<Option<String>, String> {
    optional_url(
        "Remote URL, to push to (enter to skip)",
        "pass --remote, or -y to leave it out",
    )
}

/// Whether to push the commits to `url`.
pub fn push(url: &str) -> Result<Option<bool>, String> {
    require_terminal("pass --push or --no-push, or -y to leave the commits unpushed")?;
    yes_or_no(&format!("Push the commits to {url}?"))
}

/// Which language to scaffold, if any. The outer `None` means the user
/// backed out; the inner one, that they chose no language.
pub fn language() -> Result<Option<Option<&'static Language>>, String> {
    require_terminal("pass -y for no language, or --language or --no-language")?;
    let label = "Language to scaffold";
    let mut items = vec!["None"];
    items.extend(language::all().iter().map(|language| language.name));
    let chosen = Select::with_theme(&*theme())
        .with_prompt(label)
        .items(&items)
        .default(0)
        .report(false)
        .interact_opt()
        .map_err(|e| failed(label, e))?;
    Ok(chosen.map(|index| index.checked_sub(1).map(|at| language::all()[at])))
}

/// Whether to add the agent instructions.
pub fn agents() -> Result<Option<bool>, String> {
    require_terminal("pass -y for AGENTS.md, or --no-agents to skip it")?;
    yes_or_no("Add AGENTS.md (instructions for coding agents)?")
}

/// Which of the `available` modules of the agent instructions to write; all
/// start checked.
pub fn modules(available: &[&'static Module]) -> Result<Option<Vec<&'static Module>>, String> {
    require_terminal("pass -y for every module, or --without to leave one out")?;
    let label = "Modules of AGENTS.md (space to toggle, enter to confirm)";
    let items: Vec<String> = available
        .iter()
        .map(|module| format!("{}: {}", module.title, module.about))
        .collect();
    let chosen = checklist(label, &items, &vec![true; available.len()])?;
    Ok(chosen.map(|chosen| chosen.into_iter().map(|index| available[index]).collect()))
}

/// Which of the `available` rules to write; those in `current` start checked.
pub fn rules(
    available: &[&'static Rule],
    current: &[&'static Rule],
) -> Result<Option<Vec<&'static Rule>>, String> {
    require_terminal("pass -y for the installed rules, or --with or --without to choose")?;
    let label = "Rules (space to toggle, enter to confirm)";
    let items: Vec<String> = available
        .iter()
        .map(|rule| format!("{}: {} ({})", rule.title, rule.about, rule.kind()))
        .collect();
    let defaults: Vec<bool> = available
        .iter()
        .map(|rule| current.iter().any(|other| other.id == rule.id))
        .collect();
    let chosen = checklist(label, &items, &defaults)?;
    Ok(chosen.map(|chosen| chosen.into_iter().map(|index| available[index]).collect()))
}

/// Whether the language gets a CI workflow.
pub fn ci() -> Result<Option<bool>, String> {
    require_terminal("pass -y for a CI workflow, or --no-ci to skip it")?;
    yes_or_no("Add a CI workflow?")
}

/// Whether to start a repository and, if so, whether to commit.
pub fn git() -> Result<Option<Setup>, String> {
    require_terminal(
        "pass -y to start a repository and commit, or --no-git or --no-commit \
         to stop short",
    )?;
    let Some(init) = yes_or_no("Start a git repository?")? else {
        return Ok(None);
    };
    if !init {
        return Ok(Some(Setup::Nothing));
    }
    let Some(commit) = yes_or_no("Commit the files?")? else {
        return Ok(None);
    };
    Ok(Some(if commit {
        Setup::Commit
    } else {
        Setup::Repository
    }))
}

/// Whether to commit each part on its own or everything at once. `each` lists
/// the parts and `single` is the subject of the one commit.
pub fn commit_style(each: &str, single: &str) -> Result<Option<Setup>, String> {
    require_terminal("pass -y for a commit per part, or --split or --single-commit")?;
    let label = "How to commit";
    let items = [
        format!("One commit per part: {each}"),
        format!("A single commit: {single}"),
    ];
    let chosen = Select::with_theme(&*theme())
        .with_prompt(label)
        .items(&items)
        .default(0)
        .report(false)
        .interact_opt()
        .map_err(|e| failed(label, e))?;
    Ok(chosen.map(|index| {
        if index == 0 {
            Setup::Commit
        } else {
            Setup::Single
        }
    }))
}

/// Whether a commit's message gets a body naming what it adds.
pub fn commit_body() -> Result<Option<bool>, String> {
    require_terminal("pass -y to keep it, or --no-commit-body to leave it out")?;
    yes_or_no("Add a body to each commit message?")
}

/// Shows the summary and prompts to confirm; `false` if declined or backed out.
pub fn confirm(summary: &str) -> Result<bool, String> {
    require_terminal("pass -y to skip the confirmation")?;
    eprintln!("{summary}");
    Ok(yes_or_no("Continue?")? == Some(true))
}

/// A yes/no prompt that starts on yes; `None` means the user backed out.
fn yes_or_no(label: &str) -> Result<Option<bool>, String> {
    Confirm::with_theme(&*theme())
        .with_prompt(label)
        .default(true)
        .interact_opt()
        .map_err(|e| failed(label, e))
}
