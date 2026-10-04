//! `forge new`: creating a project from the arguments and the user's answers.

mod choose;
mod summary;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use clap::Args;
use clap::builder::PossibleValuesParser;

use super::{Stop, help_list};
use crate::agent::{self, Agents, Facts};
use crate::base::{self, Base, Piece, Values};
use crate::error::Error;
use crate::generate::{Created, Step, Warning};
use crate::git::{Remote, Setup};
use crate::language::{self, Scaffold};
use crate::requirements::Requirement;
use crate::{generate, git, interactive, requirements, system, target};
use choose::{
    choose_ci, choose_commit_body, choose_commits, choose_description, choose_git, choose_holder,
    choose_language, choose_modules, choose_pieces, choose_remote, choose_remote_url,
    choose_repository,
};
use summary::summary;

#[derive(Args)]
#[command(after_help = modules_footer())]
pub(super) struct NewArgs {
    /// Project name: the README title and, unless --dir is given, the
    /// directory to create.
    name: Option<String>,
    /// Directory to create instead of ./NAME; it must not exist.
    #[arg(long)]
    dir: Option<PathBuf>,
    /// One line about the project, for the README and the manifest.
    #[arg(long, value_name = "TEXT")]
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
    /// Skip the editor, OS and .env lines of the .gitignore.
    #[arg(long)]
    no_gitignore: bool,
    /// Language to scaffold on top of the base files.
    #[arg(
        long,
        value_name = "LANGUAGE",
        value_parser = PossibleValuesParser::new(language::all().iter().map(|language| language.id)),
        conflicts_with = "no_language"
    )]
    language: Option<String>,
    /// Scaffold no language.
    #[arg(long)]
    no_language: bool,
    /// Skip the language's CI workflow.
    #[arg(long)]
    no_ci: bool,
    /// Skip the AGENTS.md.
    #[arg(long)]
    no_agents: bool,
    /// Leave a module out of the AGENTS.md; repeat for several.
    #[arg(
        long,
        value_name = "MODULE",
        value_parser = PossibleValuesParser::new(agent::ALL.iter().map(|module| module.id)),
        hide_possible_values = true,
        conflicts_with = "no_agents"
    )]
    without: Vec<String>,
    /// Skip git entirely: no repository, no commit.
    #[arg(long)]
    no_git: bool,
    /// Start the repository but don't commit.
    #[arg(long)]
    no_commit: bool,
    /// Commit everything at once instead of each part on its own.
    #[arg(long, conflicts_with_all = ["split", "no_commit", "no_git"])]
    single_commit: bool,
    /// Commit each part on its own; what -y does.
    #[arg(long, conflicts_with_all = ["no_commit", "no_git"])]
    split: bool,
    /// Leave the reasoning out of a commit's message; only the subject names
    /// what it holds.
    #[arg(long, conflicts_with_all = ["no_commit", "no_git"])]
    no_commit_body: bool,
    /// The project's repository, for the manifest.
    #[arg(long, value_name = "URL")]
    repository: Option<String>,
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
    /// Say what would be created, in a scratch directory, and write nothing.
    #[arg(long, conflicts_with_all = ["quiet", "push"])]
    dry_run: bool,
    /// Say what each part wrote and committed.
    #[arg(long, short, conflicts_with = "quiet")]
    verbose: bool,
    /// Print errors only.
    #[arg(long, short)]
    quiet: bool,
}

/// The modules of the AGENTS.md with what each covers: the end of `forge new --help`.
fn modules_footer() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        help_list(
            "Modules of the AGENTS.md, for --without:",
            agent::ALL
                .iter()
                .map(|module| (module.id, module.about.to_string())),
        )
    })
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
    let language = choose_language(&args)?;
    let ci = match language {
        Some(_) => choose_ci(&args)?,
        None => false,
    };
    if let Some(language) = language {
        check_requirements(&target_dir, &language.requires.iter().collect::<Vec<_>>())?;
    }
    let description = choose_description(&args, &pieces, language.is_some())?;
    let repository = choose_repository(&args, language.is_some())?;

    let setup = choose_git(&args)?;
    if setup != Setup::Nothing {
        check_requirements(&target_dir, &[&git::FOR_REPOSITORY])?;
    }

    let remote_url = choose_remote_url(&args, setup)?;
    let scaffold = language.map(|language| Scaffold {
        language,
        name: &name,
        license: pieces.contains(&Piece::License).then_some(license),
        description: description.as_deref(),
        repository: repository.as_deref(),
        ci,
    });
    let remote = choose_remote(&args, setup, remote_url)?;

    let facts = Facts {
        name: &name,
        language,
        ci,
        git: setup != Setup::Nothing,
        changelog: pieces.contains(&Piece::Changelog),
    };
    let choice = choose_modules(&args, &facts)?;
    let agents = choice.as_ref().map(|choice| Agents {
        facts,
        modules: &choice.modules,
    });

    if let Some(scaffold) = &scaffold {
        scaffold.check(&target_dir)?;
    }

    let git_holder = from_git.then(|| holder.clone());
    let values = Values {
        name: name.clone(),
        holder: holder.clone(),
        year,
        license,
        description: description.clone(),
    };
    let base = Base {
        pieces: &pieces,
        values: &values,
    };
    let mut steps: Vec<&dyn Step> = vec![&base];
    if let Some(scaffold) = &scaffold {
        steps.push(scaffold);
    }
    if let Some(agents) = &agents {
        steps.push(agents);
    }
    let setup = choose_commits(&args, setup, &steps)?;
    let with_body = choose_commit_body(&args, setup)?;

    let asked = summary(
        &target_dir,
        &pieces,
        &holder,
        scaffold.as_ref(),
        choice.as_ref(),
        setup,
        remote.as_ref(),
    );
    if !args.yes && !args.dry_run && !interactive::confirm(&asked)? {
        return Err(Stop::Cancelled);
    }
    if args.dry_run {
        return dry_run(
            &name,
            &target_dir,
            &steps,
            setup,
            git_holder.as_deref(),
            remote.as_ref(),
            with_body,
        );
    }
    let mut created = generate::new_project(
        &target_dir,
        &steps,
        setup,
        git_holder.as_deref(),
        remote.as_ref(),
        with_body,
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
        let closing = format!("Generated {name} at {}", target_dir.display());
        print!("{}", said(&created, args.verbose, &closing));
    }
    Ok(())
}

/// What a finished run tells the user: what each part did, if `verbose`, and
/// then `closing`.
fn said(created: &Created, verbose: bool, closing: &str) -> String {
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
        if let Some(subject) = &created.together {
            said.push_str(&format!("committed all of it as \"{subject}\"\n"));
        }
        if created.pushed {
            said.push_str("pushed to origin\n");
        }
    }
    said.push_str(&format!("{closing}\n"));
    said
}

/// Makes the project in a scratch directory, says what it holds, and removes
/// it, so nothing is written to `target_dir` and nothing is pushed.
fn dry_run(
    name: &str,
    target_dir: &Path,
    steps: &[&dyn Step],
    setup: Setup,
    holder: Option<&str>,
    remote: Option<&Remote>,
    with_body: bool,
) -> Result<(), Stop> {
    let scratch = system::Scratch::create()?;
    let created = generate::new_project(
        &scratch.path().join(name),
        steps,
        setup,
        holder,
        remote,
        with_body,
    )
    // The scratch directory is gone by the time anyone reads where it was left.
    .map_err(|error| match error {
        Error::Incomplete { cause, .. } => *cause,
        other => other,
    })?;
    for warning in &created.warnings {
        eprintln!("forge: warning: {warning}");
    }
    let closing = format!(
        "Would generate {name} at {}; nothing was written.",
        target_dir.display()
    );
    print!("{}", said(&created, true, &closing));
    Ok(())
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
