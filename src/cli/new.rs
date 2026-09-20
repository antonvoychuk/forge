//! `forge new`: creating a project from the arguments and the user's answers.

mod choose;

use std::path::{Path, PathBuf};

use clap::Args;
use clap::builder::PossibleValuesParser;

use crate::base::{self, Base, Piece, Values};
use crate::{generate, system, target};
use choose::{choose_holder, choose_pieces};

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
    /// License to write.
    #[arg(
        long,
        value_name = "ID",
        value_parser = PossibleValuesParser::new(base::licenses().iter().map(|license| license.id)),
        conflicts_with = "no_license"
    )]
    license: Option<String>,
    /// LICENSE holder, instead of git's user.name.
    #[arg(long, value_name = "NAME", conflicts_with = "no_license")]
    holder: Option<String>,
    /// Skip the README.
    #[arg(long)]
    no_readme: bool,
    /// Skip the LICENSE.
    #[arg(long)]
    no_license: bool,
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
    let (holder, year) = if pieces.contains(&Piece::License) {
        (choose_holder(&args)?, system::current_year()?)
    } else {
        (String::new(), String::new())
    };
    let license = match &args.license {
        Some(id) => base::find_license(id).ok_or_else(|| format!("unknown license {id:?}"))?,
        None => &base::MIT,
    };
    let description = match &args.description {
        Some(text) => base::clean_description(text).map_err(|e| format!("--description: {e}"))?,
        None => None,
    };
    let values = Values {
        name: args.name.clone(),
        holder,
        year,
        license,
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
