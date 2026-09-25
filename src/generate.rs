//! Creating a project: its directory, and the parts written into it.

use std::fmt;
use std::path::Path;

use crate::error::Error;
use crate::git::{self, Remote, Setup};
use crate::target::create_target;
use crate::text;

/// One part of a new project. Its files are committed together, under a
/// message made from its name and summary.
pub trait Step {
    /// What the part is called in a commit subject: "base files".
    fn name(&self) -> String;

    /// What the part is for, in a sentence or two, for a commit body.
    fn summary(&self) -> String;

    /// Writes the step's files into `dir`, which already exists.
    fn write(&self, dir: &Path) -> Result<(), Error>;
}

/// Something to tell the user about a project that was generated.
pub enum Warning {
    /// The LICENSE holder is not the name the commits carry.
    Committer { holder: String, committer: String },
    /// A push was asked for, but no commit was made.
    NothingToPush,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Warning::Committer { holder, committer } => write!(
                f,
                "the LICENSE holder is {holder:?}, but commits in the new repository are made \
                 as {committer:?}: git uses a different identity for this directory"
            ),
            Warning::NothingToPush => write!(f, "nothing was pushed: no commit was made"),
        }
    }
}

/// Creates `target_dir`, which must not exist, and runs `steps` in it. `setup`
/// says how much git to use: none, a repository, or a commit per step. `remote`
/// is where the repository sends its commits; pushing them is `push`'s job.
/// `holder` is the LICENSE holder when it is git's configured name, which the
/// new repository's own configuration can override. A failure after the
/// directory exists says where it was left.
pub fn new_project(
    target_dir: &Path,
    steps: &[&dyn Step],
    setup: Setup,
    holder: Option<&str>,
    remote: Option<&Remote>,
) -> Result<Vec<Warning>, Error> {
    create_target(target_dir)?;
    populate(target_dir, steps, setup, holder, remote).map_err(|cause| Error::Incomplete {
        path: target_dir.to_path_buf(),
        cause: Box::new(cause),
    })
}

/// Pushes the commits of the project at `target_dir` to its remote, and says
/// whether it did: it does not when there are no commits. A failure says that
/// the project exists without them.
pub fn push(target_dir: &Path) -> Result<bool, Error> {
    let send = || {
        if !git::has_commits(target_dir)? {
            return Ok(false);
        }
        git::push(target_dir).map(|()| true)
    };
    send().map_err(|cause| Error::Unpushed {
        path: target_dir.to_path_buf(),
        cause: Box::new(cause),
    })
}

fn populate(
    target_dir: &Path,
    steps: &[&dyn Step],
    setup: Setup,
    holder: Option<&str>,
    remote: Option<&Remote>,
) -> Result<Vec<Warning>, Error> {
    let mut warnings = Vec::new();
    if setup != Setup::Nothing {
        git::init(target_dir)?;
        if let Some(remote) = remote {
            git::add_remote(target_dir, &remote.url)?;
        }
    }
    if let (Setup::Commit, Some(holder)) = (setup, holder)
        && let Some(committer) = git::user_name(target_dir)?.filter(|name| name != holder)
    {
        warnings.push(Warning::Committer {
            holder: holder.to_string(),
            committer,
        });
    }
    for step in steps {
        step.write(target_dir)?;
        if setup == Setup::Commit {
            commit(target_dir, &message(&[*step]))?;
        }
    }
    Ok(warnings)
}

/// Commits what the parts wrote, if they wrote anything.
fn commit(dir: &Path, message: &str) -> Result<(), Error> {
    let files = git::changes(dir)?;
    if files.is_empty() {
        return Ok(());
    }
    git::commit(dir, message, &files)
}

/// The commit message for the `steps` committed together: a subject naming
/// them, then what each is for.
pub fn message(steps: &[&dyn Step]) -> String {
    let names: Vec<String> = steps.iter().map(|step| step.name()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let body: Vec<String> = steps
        .iter()
        .map(|step| format!("{}\n", step.summary()))
        .collect();
    format!(
        "chore: add {}\n\n{}",
        text::join_and(&names),
        body.join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Part(String, String);

    fn part(name: &str, summary: &str) -> Part {
        Part(name.to_string(), summary.to_string())
    }

    impl Step for Part {
        fn name(&self) -> String {
            self.0.clone()
        }

        fn summary(&self) -> String {
            self.1.clone()
        }

        fn write(&self, _: &Path) -> Result<(), Error> {
            Ok(())
        }
    }

    #[test]
    fn a_message_names_the_parts_and_gives_each_its_own_paragraph() {
        let a = part("base files", "README.md and LICENSE.");
        let b = part("second part", "Its summary.");
        let c = part("third part", "Another summary.");

        assert_eq!(
            message(&[&a]),
            "chore: add base files\n\nREADME.md and LICENSE.\n"
        );
        assert_eq!(
            message(&[&a, &b, &c]),
            "chore: add base files, second part and third part\n\n\
             README.md and LICENSE.\n\nIts summary.\n\nAnother summary.\n"
        );
    }
}
