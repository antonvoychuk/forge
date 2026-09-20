//! `forge new`: creating a project from the arguments and the user's answers.

mod choose;

use std::path::{Path, PathBuf};

use clap::Args;

use crate::base::{self, Base, Values};
use crate::{generate, target};
use choose::choose_pieces;

#[derive(Args)]
pub(super) struct NewArgs {
    /// Project name: the README title and, unless --dir is given, the
    /// directory to create.
    name: String,
    /// Directory to create instead of ./NAME; it must not exist.
    #[arg(long)]
    dir: Option<PathBuf>,
    /// One line about the project, for the README.
    #[arg(long, value_name = "TEXT", conflicts_with = "no_readme")]
    description: Option<String>,
    /// Skip the README.
    #[arg(long)]
    no_readme: bool,
    /// Skip the CHANGELOG.
    #[arg(long)]
    no_changelog: bool,
    /// Skip the .gitignore.
    #[arg(long)]
    no_gitignore: bool,
}

/// Creates a project from the arguments of `forge new`.
pub(super) fn run(args: NewArgs) -> Result<(), Box<dyn std::error::Error>> {
    target::validate_project_name(&args.name)?;
    let target_dir = target::resolve_dir(args.dir.as_deref().unwrap_or(Path::new(&args.name)))?;

    let pieces = choose_pieces(&args);
    let description = match &args.description {
        Some(text) => base::clean_description(text).map_err(|e| format!("--description: {e}"))?,
        None => None,
    };
    let values = Values {
        name: args.name.clone(),
        description,
    };
    let base = Base {
        pieces: &pieces,
        values: &values,
    };
    generate::new_project(&target_dir, &[&base])?;
    println!("Generated {} at {}", args.name, target_dir.display());
    Ok(())
}
