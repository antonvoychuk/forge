//! `forge new`: creating a project from the arguments and the user's answers.

mod choose;
mod summary;

use std::path::{Path, PathBuf};

use clap::Args;
use clap::builder::PossibleValuesParser;

use super::Stop;
use crate::base::{self, Base, Piece, Values};
use crate::error::Error;
use crate::generate::{Created, Step, Warning};
use crate::git::Setup;
use crate::requirements::Requirement;
use crate::{generate, git, interactive, requirements, system, target};
use choose::{
    choose_description, choose_git, choose_holder, choose_pieces, choose_remote, choose_remote_url,
};
use summary::summary;

#[derive(Args)]
pub(super) struct NewArgs {
    /// Project name: the README title and, unless --dir is given, the
    /// directory to create.
    name: Option<String>,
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
    /// Skip git entirely: no repository, no commit.
    #[arg(long)]
    no_git: bool,
    /// Start the repository but don't commit.
    #[arg(long)]
    no_commit: bool,
    /// Add this URL as the remote `origin`, and ask whether to push the
    /// commits to it.
    #[arg(long, value_name = "URL", conflicts_with = "no_git")]
    remote: Option<String>,
    /// Push the commits without asking.
    #[arg(
        long,
        requires = "remote",
        conflicts_with_all = ["no_push", "no_commit"]
    )]
    push: bool,
    /// Leave the commits unpushed.
    #[arg(long, requires = "remote")]
    no_push: bool,
    /// Accept every default without prompting.
    #[arg(long, short)]
    yes: bool,
    /// Say what each part wrote and committed.
    #[arg(long, short, conflicts_with = "quiet")]
    verbose: bool,
    /// Print errors only.
    #[arg(long, short)]
    quiet: bool,
}

/// Creates a project from the arguments of `forge new`.
pub(super) fn run(args: NewArgs) -> Result<(), Stop> {
    let dir = args.dir.as_deref();
    // An existing --dir is refused before any prompt.
    if let Some(dir) = dir {
        target::ensure_target_free(dir)?;
    }
    let name = match &args.name {
        Some(name) => {
            target::validate_project_name(name)?;
            name.clone()
        }
        None => interactive::name(|name| {
            target::validate_project_name(name).map_err(|e| e.to_string())
        })?
        .ok_or(Stop::Cancelled)?,
    };
    let target_dir = choose_dir(&args, &name)?;

    let pieces = choose_pieces(&args)?;
    let (holder, from_git, year) = if pieces.contains(&Piece::License) {
        let year = system::current_year()?;
        let (holder, from_git) = choose_holder(&args)?;
        (holder, from_git, year)
    } else {
        (String::new(), false, String::new())
    };
    let license = match &args.license {
        Some(id) => base::find_license(id).ok_or_else(|| format!("unknown license {id:?}"))?,
        None => &base::MIT,
    };
    let description = choose_description(&args, &pieces)?;

    let setup = choose_git(&args)?;
    if setup != Setup::Nothing {
        check_requirements(&target_dir, &[&git::FOR_REPOSITORY])?;
    }

    let remote_url = choose_remote_url(&args, setup)?;
    let remote = choose_remote(&args, setup, remote_url)?;

    if !args.yes
        && !interactive::confirm(&summary(
            &target_dir,
            &pieces,
            &holder,
            setup,
            remote.as_ref(),
        ))?
    {
        return Err(Stop::Cancelled);
    }
    let git_holder = from_git.then(|| holder.clone());
    let values = Values {
        name: name.clone(),
        holder,
        year,
        license,
        description,
    };
    let base = Base {
        pieces: &pieces,
        values: &values,
    };
    let steps: Vec<&dyn Step> = vec![&base];
    let mut created = generate::new_project(
        &target_dir,
        &steps,
        setup,
        git_holder.as_deref(),
        remote.as_ref(),
    )?;
    let to_push = remote.as_ref().is_some_and(|remote| remote.push);
    created.pushed = to_push
        && generate::push(&target_dir, || {
            if !args.quiet {
                eprintln!("Pushing to origin...");
            }
        })?;
    if !created.pushed && (args.push || to_push) {
        created.warnings.push(Warning::NothingToPush);
    }
    if !args.quiet {
        for warning in &created.warnings {
            eprintln!("forge: warning: {warning}");
        }
        print!("{}", said(&created, args.verbose, &name, &target_dir));
    }
    Ok(())
}

/// What a finished run tells the user: what each part did, if `verbose`, and
/// where the project is.
fn said(created: &Created, verbose: bool, name: &str, target_dir: &Path) -> String {
    let mut said = String::new();
    if verbose {
        for done in &created.steps {
            said.push_str(&format!("{}\n", done.name));
            let files: Vec<String> = done.files.iter().map(|f| f.display().to_string()).collect();
            if files.is_empty() {
                said.push_str("  wrote nothing\n");
            } else {
                said.push_str(&format!("  wrote {}\n", files.join(", ")));
            }
            if let Some(commit) = &done.commit {
                said.push_str(&format!("  committed \"{commit}\"\n"));
            }
        }
        if created.pushed {
            said.push_str("pushed to origin\n");
        }
    }
    said.push_str(&format!("Generated {name} at {}\n", target_dir.display()));
    said
}

/// The directory to create: `--dir`, or else the one the user picks, starting
/// from `./NAME`, which `-y` takes as it is. It must not exist.
fn choose_dir(args: &NewArgs, name: &str) -> Result<PathBuf, Stop> {
    let dir = match (&args.dir, args.yes) {
        (Some(dir), _) => dir.clone(),
        (None, true) => PathBuf::from(name),
        (None, false) => {
            let check = |text: &str| check_dir(Path::new(text)).map_err(|e| e.to_string());
            let picked = interactive::directory(&format!("./{name}"), check)?;
            PathBuf::from(picked.ok_or(Stop::Cancelled)?)
        }
    };
    check_dir(&dir)?;
    Ok(target::resolve_dir(&dir)?)
}

/// Checks that `dir` names a directory that can be created.
fn check_dir(dir: &Path) -> Result<(), Error> {
    target::ensure_target_free(&target::resolve_dir(dir)?)
}

/// Checks that the programs the language needs are installed and recent
/// enough. They are run from the nearest directory of the target that exists,
/// because a file there can select a different version of a program.
fn check_requirements(target_dir: &Path, needs: &[&Requirement]) -> Result<(), Error> {
    requirements::check(target::existing_ancestor(target_dir)?, needs)
}
