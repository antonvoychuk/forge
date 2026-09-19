//! Command-line layer: reading the arguments and talking to the user.

use clap::Parser;
use clap::builder::styling::{AnsiColor, Styles};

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
struct Cli {}

/// Runs forge for the arguments the process was started with.
pub fn run() {
    Cli::parse();
}
