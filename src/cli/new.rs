//! `forge new`: creating a project from the arguments and the user's answers.

use std::path::{Path, PathBuf};

use clap::Args;

use crate::{generate, target};

#[derive(Args)]
pub(super) struct NewArgs {
    /// Project name: the README title and, unless --dir is given, the
    /// directory to create.
    name: String,
    /// Directory to create instead of ./NAME; it must not exist.
    #[arg(long)]
    dir: Option<PathBuf>,
}

/// Creates a project from the arguments of `forge new`.
pub(super) fn run(args: NewArgs) -> Result<(), Box<dyn std::error::Error>> {
    target::validate_project_name(&args.name)?;
    let target_dir = target::resolve_dir(args.dir.as_deref().unwrap_or(Path::new(&args.name)))?;

    generate::new_project(&target_dir)?;
    println!("Generated {} at {}", args.name, target_dir.display());
    Ok(())
}
