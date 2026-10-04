//! The choices of `forge new`: each is settled by a flag, or asked of the user.

use std::path::Path;

use super::NewArgs;
use crate::agent::{self, Choice, Facts};
use crate::base::{self, Piece};
use crate::cli::Stop;
use crate::error::plain;
use crate::generate::{self, Step};
use crate::git::{Remote, Setup};
use crate::language::{self, Language};
use crate::{git, interactive, system};

/// A flag settles the description; `-y` alone leaves it out. It has to be
/// written somewhere, so the question is asked only when there is a README or a
/// manifest.
pub(super) fn choose_description(
    args: &NewArgs,
    pieces: &[Piece],
    has_language: bool,
) -> Result<Option<String>, Stop> {
    match &args.description {
        Some(text) => {
            base::clean_description(text).map_err(|e| Stop::Failed(format!("--description: {e}")))
        }
        None if args.yes || !(pieces.contains(&Piece::Readme) || has_language) => Ok(None),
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

/// A flag settles the language question; `-y` alone means no language.
pub(super) fn choose_language(args: &NewArgs) -> Result<Option<&'static Language>, Stop> {
    match &args.language {
        Some(id) => language::find(id)
            .map(Some)
            .ok_or_else(|| Stop::Failed(format!("unknown language {id:?}"))),
        None if args.no_language || args.yes => Ok(None),
        None => interactive::language()?.ok_or(Stop::Cancelled),
    }
}

pub(super) fn choose_ci(args: &NewArgs) -> Result<bool, Stop> {
    if args.no_ci {
        Ok(false)
    } else if args.yes {
        Ok(true)
    } else {
        interactive::ci()?.ok_or(Stop::Cancelled)
    }
}

/// The modules of the AGENTS.md, or `None` for no AGENTS.md. A flag settles
/// the question; `-y` alone writes every module the project can use.
pub(super) fn choose_modules(args: &NewArgs, facts: &Facts) -> Result<Option<Choice>, Stop> {
    if args.no_agents {
        return Ok(None);
    }
    let available = agent::available(facts);
    let modules = if args.yes || !args.without.is_empty() {
        agent::select(&available, &args.without)
    } else if interactive::agents()?.ok_or(Stop::Cancelled)? {
        interactive::modules(&available)?.ok_or(Stop::Cancelled)?
    } else {
        return Ok(None);
    };
    Ok(Some(agent::choice(&available, modules)))
}

/// A flag settles the git setup; `-y` alone starts a repository and commits.
pub(super) fn choose_git(args: &NewArgs) -> Result<Setup, Stop> {
    Ok(if args.no_git {
        Setup::Nothing
    } else if args.no_commit {
        Setup::Repository
    } else if args.yes || args.split || args.single_commit {
        Setup::Commit
    } else {
        interactive::git()?.ok_or(Stop::Cancelled)?
    })
}

/// The manifest's repository URL: `--repository`, or else, when the user is
/// asked, an answer. `None` when there is none, or no manifest to put it in.
pub(super) fn choose_repository(
    args: &NewArgs,
    has_language: bool,
) -> Result<Option<String>, Stop> {
    let url = match &args.repository {
        Some(url) => url.trim().to_string(),
        None if args.yes || !has_language => return Ok(None),
        None => match interactive::repository()? {
            Some(url) => url,
            None => return Ok(None),
        },
    };
    git::check_url(&url).map_err(|e| Stop::Failed(format!("--repository: {e}")))?;
    Ok(Some(url))
}

/// The remote's URL: `--remote`, or else, when the user is asked, an answer.
/// `None` when there is none. It is asked for only when git can use it as a
/// remote.
pub(super) fn choose_remote_url(args: &NewArgs, setup: Setup) -> Result<Option<String>, Stop> {
    let url = match &args.remote {
        Some(url) => url.trim().to_string(),
        None if args.yes || setup == Setup::Nothing => return Ok(None),
        None => match interactive::remote()? {
            Some(url) => url,
            None => return Ok(None),
        },
    };
    git::check_url(&url).map_err(|e| Stop::Failed(format!("--remote: {e}")))?;
    absolute_if_local(url).map(Some)
}

/// `url`, made absolute when it is a path that exists relative to where forge
/// was run: git reads a relative path from the new project's directory, which
/// is somewhere else. Like git, anything that exists is taken to be a path.
fn absolute_if_local(url: String) -> Result<String, Stop> {
    let path = Path::new(&url);
    if !path.is_relative() || !path.exists() {
        return Ok(url);
    }
    let absolute = std::path::absolute(path)
        .map_err(|e| Stop::Failed(format!("--remote: {url}: {}", plain(&e))))?;
    absolute.into_os_string().into_string().map_err(|_| {
        Stop::Failed(format!(
            "--remote: {url}: the current directory's path is not valid UTF-8"
        ))
    })
}

/// The remote the repository gets and whether to push to it: the flags
/// settle it, and without one, `-y` leaves it unpushed and otherwise the
/// user is asked. There is no remote without git, and nothing to push
/// without commits.
pub(super) fn choose_remote(
    args: &NewArgs,
    setup: Setup,
    remote_url: Option<String>,
) -> Result<Option<Remote>, Stop> {
    let Some(url) = remote_url.filter(|_| setup != Setup::Nothing) else {
        return Ok(None);
    };
    let push = match push_from_flags(setup, args.push, args.no_push, args.yes) {
        Push::Yes => true,
        Push::No => false,
        Push::Ask => interactive::push(&git::redact_url(&url))?.ok_or(Stop::Cancelled)?,
    };
    Ok(Some(Remote { url, push }))
}

/// What the flags settle about pushing.
#[derive(Debug, PartialEq, Eq)]
enum Push {
    Yes,
    No,
    /// The flags leave it open, so the user is asked.
    Ask,
}

/// Whether to push: never without a commit or with `--no-push`, always with
/// `--push`, and otherwise not with `-y` and up to the user.
fn push_from_flags(setup: Setup, push: bool, no_push: bool, yes: bool) -> Push {
    if !setup.commits() || no_push {
        Push::No
    } else if push {
        Push::Yes
    } else if yes {
        Push::No
    } else {
        Push::Ask
    }
}

/// How the commits are made, once there is more than one part to commit: a
/// flag settles it, and `-y` alone commits each part.
pub(super) fn choose_commits(
    args: &NewArgs,
    setup: Setup,
    steps: &[&dyn Step],
) -> Result<Setup, Stop> {
    if setup != Setup::Commit || steps.len() < 2 {
        return Ok(setup);
    }
    if args.single_commit {
        return Ok(Setup::Single);
    }
    if args.yes || args.split {
        return Ok(Setup::Commit);
    }
    let names: Vec<String> = steps.iter().map(|step| step.name()).collect();
    let subject = generate::message(steps, true);
    let subject = subject.lines().next().unwrap_or_default();
    interactive::commit_style(&names.join(", "), subject)?.ok_or(Stop::Cancelled)
}

/// Whether a commit's message gets a body; a flag settles it, and `-y` alone
/// keeps it. Asked only once there is a commit to word.
pub(super) fn choose_commit_body(args: &NewArgs, setup: Setup) -> Result<bool, Stop> {
    if !setup.commits() {
        return Ok(true);
    }
    if args.no_commit_body {
        Ok(false)
    } else if args.yes {
        Ok(true)
    } else {
        interactive::commit_body()?.ok_or(Stop::Cancelled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushing_is_settled_by_the_flags_and_left_to_the_user_otherwise() {
        use Push::{Ask, No, Yes};
        let commit = Setup::Commit;
        // Setup, --push, --no-push, -y.
        for (setup, push, no_push, yes, expected) in [
            (commit, false, false, false, Ask),
            (commit, false, false, true, No),
            (commit, true, false, false, Yes),
            (commit, true, false, true, Yes),
            (commit, false, true, false, No),
            (commit, false, true, true, No),
            (Setup::Repository, true, false, false, No),
            (Setup::Repository, false, false, false, No),
            (Setup::Single, true, false, false, Yes),
            (Setup::Nothing, true, false, false, No),
        ] {
            assert_eq!(
                push_from_flags(setup, push, no_push, yes),
                expected,
                "{push} {no_push} {yes}"
            );
        }
    }
}
