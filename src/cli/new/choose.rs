//! The choices of `forge new`: each is settled by a flag, or asked of the user.

use super::NewArgs;
use crate::base::{self, Piece};
use crate::cli::Stop;
use crate::git::Setup;
use crate::{interactive, system};

/// A flag settles the description; `-y` alone leaves it out. It has to be
/// written somewhere, so the question is asked only when the README exists.
pub(super) fn choose_description(args: &NewArgs, pieces: &[Piece]) -> Result<Option<String>, Stop> {
    match &args.description {
        Some(text) => {
            base::clean_description(text).map_err(|e| Stop::Failed(format!("--description: {e}")))
        }
        None if args.yes || !pieces.contains(&Piece::Readme) => Ok(None),
        None => Ok(interactive::description()?),
    }
}

/// Any `--no-*` flag settles which pieces are written; a flag can only turn one off.
pub(super) fn choose_pieces(args: &NewArgs) -> Result<Vec<Piece>, Stop> {
    let left_out = |piece| match piece {
        Piece::Readme => args.no_readme,
        Piece::License => args.no_license,
        Piece::Changelog => args.no_changelog,
        Piece::Gitignore => args.no_gitignore,
    };
    if !args.yes && !Piece::ALL.into_iter().any(left_out) {
        return interactive::pieces()?.ok_or(Stop::Cancelled);
    }
    Ok(Piece::ALL
        .into_iter()
        .filter(|piece| !left_out(*piece))
        .collect())
}

/// The LICENSE holder: `--holder`, or else git's `user.name`, edited by the
/// user unless `--yes`. Also says whether it is still git's name.
pub(super) fn choose_holder(args: &NewArgs) -> Result<(String, bool), Stop> {
    if let Some(holder) = &args.holder {
        let holder = holder.trim();
        base::check_holder(holder).map_err(|e| Stop::Failed(format!("--holder: {e}")))?;
        return Ok((holder.to_string(), false));
    }
    let configured = system::git_user_name()?;
    match (configured, args.yes) {
        (Some(name), true) => Ok((name, true)),
        (None, true) => Err(Stop::Failed(
            "no name configured in git (git config user.name), and --yes can't prompt: \
             set user.name, pass --holder or run without --yes"
                .to_string(),
        )),
        (suggestion, false) => {
            let holder = interactive::holder(suggestion.as_deref())?.ok_or(Stop::Cancelled)?;
            let from_git = suggestion.as_deref() == Some(holder.as_str());
            Ok((holder, from_git))
        }
    }
}

/// A flag settles the git setup; `-y` alone starts a repository and commits.
pub(super) fn choose_git(args: &NewArgs) -> Result<Setup, Stop> {
    Ok(if args.no_git {
        Setup::Nothing
    } else if args.no_commit {
        Setup::Repository
    } else if args.yes {
        Setup::Commit
    } else {
        interactive::git()?.ok_or(Stop::Cancelled)?
    })
}
