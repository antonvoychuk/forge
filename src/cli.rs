//! Command-line layer: reading the arguments and talking to the user.

mod doctor;
mod new;
mod rules;

use clap::builder::styling::{AnsiColor, Styles};
use clap::{Parser, Subcommand};

use crate::error::Error;
use crate::interactive;

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Green.on_default().bold())
    .usage(AnsiColor::Green.on_default().bold())
    .literal(AnsiColor::Cyan.on_default().bold())
    .placeholder(AnsiColor::Cyan.on_default());

#[derive(Parser)]
#[command(
    name = "forge",
    version,
    about,
    after_help = concat!("Report problems at ", env!("CARGO_PKG_REPOSITORY"), "/issues"),
    styles = STYLES,
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new project.
    New(Box<new::NewArgs>),
    /// Check the programs forge needs.
    Doctor,
    /// Write your own instructions for coding agents into their user-level files.
    Rules(rules::RulesArgs),
}

/// A list of ids and what each covers, under `heading`: the end of a help text.
fn help_list(heading: &str, rows: impl Iterator<Item = (&'static str, String)>) -> String {
    let rows: Vec<_> = rows.collect();
    let width = rows.iter().map(|(id, _)| id.len()).max().unwrap_or(0);
    let (head, name) = (STYLES.get_header(), STYLES.get_literal());
    let mut text = format!("{head}{heading}{head:#}\n");
    for (id, about) in rows {
        text.push_str(&format!("  {name}{id:width$}{name:#}  {about}\n"));
    }
    text.pop();
    text
}

/// Why a run stopped early: the user cancelled it, or it failed.
pub enum Stop {
    Cancelled,
    Failed(String),
}

impl From<Error> for Stop {
    fn from(error: Error) -> Self {
        Stop::Failed(error.to_string())
    }
}

impl From<String> for Stop {
    fn from(message: String) -> Self {
        Stop::Failed(message)
    }
}

/// Runs forge for the arguments the process was started with.
pub fn run() -> Result<(), Stop> {
    // Best effort: forge still runs without it, just without the fix.
    let _ = interactive::restore_cursor_on_ctrl_c();
    match Cli::parse().command {
        Command::New(args) => new::run(*args),
        Command::Doctor => doctor::run(),
        Command::Rules(args) => rules::run(args),
    }
}
