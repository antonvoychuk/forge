//! `forge rules`: the user's own instructions for coding agents.

use std::path::PathBuf;
use std::sync::OnceLock;

use clap::Args;
use clap::builder::PossibleValuesParser;

use super::{Stop, help_list};
use crate::interactive;
use crate::rules::{self, Installed, Removed, Rule};

#[derive(Args)]
#[command(after_help = rules_footer())]
pub(super) struct RulesArgs {
    /// Add a rule to those written, such as an opt-in one; repeat for several.
    #[arg(
        long,
        value_name = "RULE",
        value_parser = rule_ids(),
        hide_possible_values = true,
        conflicts_with = "remove"
    )]
    with: Vec<String>,
    /// Leave a rule out, such as a default one; repeat for several.
    #[arg(
        long,
        value_name = "RULE",
        value_parser = rule_ids(),
        hide_possible_values = true,
        conflicts_with = "remove"
    )]
    without: Vec<String>,
    /// Show the instructions without writing them.
    #[arg(long, conflicts_with = "remove")]
    print: bool,
    /// Take the instructions out of the files, keeping the rest of them.
    #[arg(long)]
    remove: bool,
    /// Write the installed rules, or the default ones, without prompting.
    #[arg(long, short, conflicts_with = "remove")]
    yes: bool,
}

fn rule_ids() -> PossibleValuesParser {
    PossibleValuesParser::new(rules::ALL.iter().map(|rule| rule.id))
}

/// The rules with what each covers: the end of `forge rules --help`.
fn rules_footer() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        let group = |default: bool, heading: &str| {
            let rows = rules::ALL
                .iter()
                .filter(|rule| rule.default == default)
                .map(|rule| (rule.id, rule.about.to_string()));
            help_list(heading, rows)
        };
        format!(
            "{}\n\n{}\n\nA run starts from the rules already installed, or from the default ones when\n\
             there are none. --with adds a rule to that set, --without takes one out.",
            group(true, "Default rules, written unless left out with --without:"),
            group(false, "Opt-in rules, written only when added with --with:"),
        )
    })
}

/// Writes, shows or removes the user-level instructions for coding agents.
pub(super) fn run(args: RulesArgs) -> Result<(), Stop> {
    if let Some(id) = args.with.iter().find(|id| args.without.contains(id)) {
        return Err(Stop::Failed(format!(
            "{id} is named by both --with and --without"
        )));
    }
    if args.remove {
        for path in rule_files()? {
            let said = match rules::remove(&path)? {
                Removed::Block => "removed the instructions from",
                Removed::File => "removed",
                Removed::Nothing => "nothing to remove in",
            };
            println!("{said} {}", path.display());
        }
        return Ok(());
    }
    // The files are known before the checklist, so a missing HOME is reported
    // before the user answers it.
    let paths = rule_files()?;
    let block = rules::block(&choose_rules(&args, &paths)?);
    if args.print {
        println!("{}", block.trim_end());
        return Ok(());
    }
    for path in paths {
        let said = match rules::install(&path, &block)? {
            Installed::Created => "created",
            Installed::Updated => "updated",
            Installed::Unchanged => "unchanged",
        };
        println!("{said} {}", path.display());
    }
    Ok(())
}

/// A flag settles which rules are written; without one the user chooses. Either
/// way it starts from the rules already installed, or from the default ones.
fn choose_rules(args: &RulesArgs, paths: &[PathBuf]) -> Result<Vec<&'static Rule>, Stop> {
    let current = rules::installed(paths)?.unwrap_or_else(rules::defaults);
    if args.yes || args.print || !args.with.is_empty() || !args.without.is_empty() {
        return Ok(rules::select(&current, &args.with, &args.without));
    }
    interactive::rules(&rules::ALL, &current)?.ok_or(Stop::Cancelled)
}

/// The files that hold the user's instructions: Claude Code's, which opencode
/// also reads when it has none of its own, and opencode's own.
fn rule_files() -> Result<Vec<PathBuf>, Stop> {
    let set = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    let home = || {
        set("HOME").map(PathBuf::from).ok_or_else(|| {
            Stop::Failed("HOME is not set, so forge can't find your user-level files".to_string())
        })
    };
    let claude = match set("CLAUDE_CONFIG_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => home()?.join(".claude"),
    };
    let opencode = match set("XDG_CONFIG_HOME") {
        Some(dir) => PathBuf::from(dir).join("opencode"),
        None => home()?.join(".config/opencode"),
    };
    Ok(vec![claude.join("CLAUDE.md"), opencode.join("AGENTS.md")])
}
