//! Creating a project: its directory, and the parts written into it.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::error::Error;
use crate::files;
use crate::git::{self, Remote, Setup};
use crate::target::create_target;
use crate::text;

/// One part of a new project. Its files are committed together, alone or with
/// the other parts.
pub trait Step {
    /// What the part is called in a commit subject: "base files".
    fn name(&self) -> String;

    /// What the part is for, in a sentence or two, for a commit body.
    fn summary(&self) -> String;

    /// Writes the step's files into `dir`, which already exists.
    fn write(&self, dir: &Path) -> Result<(), Error>;
}

/// What a run did, for the caller to report.
pub struct Created {
    pub warnings: Vec<Warning>,
    /// What each part wrote, in order.
    pub steps: Vec<Done>,
    /// The subject of the one commit that holds every part, when they are
    /// committed together.
    pub together: Option<String>,
    /// Whether the commits were pushed.
    pub pushed: bool,
}

/// What one part wrote and committed.
pub struct Done {
    pub name: String,
    /// The files it added or changed, relative to the project.
    pub files: Vec<PathBuf>,
    /// The subject of its commit, when it was committed.
    pub commit: Option<String>,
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
/// says how much git to use: none, a repository, a commit per part or one
/// commit. `remote` is where the repository sends its commits; pushing them is
/// `push`'s job. `holder` is the LICENSE holder when it is git's configured
/// name, which the new repository's own configuration can override.
/// `with_body` says whether a commit's message gets a body naming what it
/// adds, on top of the subject that always names the parts. A failure after
/// the directory exists says where it was left.
pub fn new_project(
    target_dir: &Path,
    steps: &[&dyn Step],
    setup: Setup,
    holder: Option<&str>,
    remote: Option<&Remote>,
    with_body: bool,
) -> Result<Created, Error> {
    create_target(target_dir)?;
    populate(target_dir, steps, setup, holder, remote, with_body).map_err(|cause| {
        Error::Incomplete {
            path: target_dir.to_path_buf(),
            cause: Box::new(cause),
        }
    })
}

/// Pushes the commits of the project at `target_dir` to its remote, and says
/// whether it did: it does not when there are no commits. `announce` is called
/// just before the push starts, which can take a while. A failure says that the
/// project exists without the commits.
pub fn push(target_dir: &Path, announce: impl FnOnce()) -> Result<bool, Error> {
    let send = || {
        if !git::has_commits(target_dir)? {
            return Ok(false);
        }
        announce();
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
    with_body: bool,
) -> Result<Created, Error> {
    let mut created = Created {
        warnings: Vec::new(),
        steps: Vec::new(),
        together: None,
        pushed: false,
    };
    if setup != Setup::Nothing {
        git::init(target_dir)?;
        if let Some(remote) = remote {
            git::add_remote(target_dir, &remote.url)?;
        }
    }
    if setup.commits()
        && let Some(holder) = holder
        && let Some(committer) = git::user_name(target_dir)?.filter(|name| name != holder)
    {
        created.warnings.push(Warning::Committer {
            holder: holder.to_string(),
            committer,
        });
    }
    for step in steps {
        let before = files::snapshot(target_dir)?;
        step.write(target_dir)?;
        let mut done = Done {
            name: step.name(),
            files: changed(&before, &files::snapshot(target_dir)?),
            commit: None,
        };
        if setup == Setup::Commit {
            let message = message(&[*step], with_body);
            if commit(target_dir, &message)? {
                done.commit = message.lines().next().map(str::to_string);
            }
        }
        created.steps.push(done);
    }
    if setup == Setup::Single {
        let message = message(steps, with_body);
        if commit(target_dir, &message)? {
            created.together = message.lines().next().map(str::to_string);
        }
    }
    Ok(created)
}

/// The files that are new in `after` or differ from `before`.
fn changed(
    before: &BTreeMap<PathBuf, Vec<u8>>,
    after: &BTreeMap<PathBuf, Vec<u8>>,
) -> Vec<PathBuf> {
    after
        .iter()
        .filter(|(path, contents)| before.get(*path) != Some(*contents))
        .map(|(path, _)| path.clone())
        .collect()
}

/// Commits what the parts wrote, if they wrote anything, and says whether it
/// did.
fn commit(dir: &Path, message: &str) -> Result<bool, Error> {
    let files = git::changes(dir)?;
    if files.is_empty() {
        return Ok(false);
    }
    git::commit(dir, message, &files)?;
    Ok(true)
}

/// The commit message for the `steps` committed together: a subject naming
/// them and, when `with_body` asks for it, a line for what each is for.
pub fn message(steps: &[&dyn Step], with_body: bool) -> String {
    let names: Vec<String> = steps.iter().map(|step| step.name()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let subject = format!("chore: add {}", text::join_and(&names));
    if !with_body {
        return format!("{subject}\n");
    }
    let body: Vec<String> = steps
        .iter()
        .map(|step| text::wrap(&step.summary(), "", "", 72))
        .collect();
    format!("{subject}\n\n{}", body.concat())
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
    fn a_new_or_different_file_counts_as_changed() {
        let map = |files: &[(&str, &str)]| {
            files
                .iter()
                .map(|(path, text)| (PathBuf::from(path), text.as_bytes().to_vec()))
                .collect::<BTreeMap<_, _>>()
        };
        let before = map(&[("kept", "1"), ("edited", "1")]);
        let after = map(&[("kept", "1"), ("edited", "2"), ("added", "1")]);

        assert_eq!(
            changed(&before, &after),
            [PathBuf::from("added"), PathBuf::from("edited")]
        );
    }

    #[test]
    fn a_message_names_the_parts_and_starts_a_line_for_each() {
        let a = part("base files", "README.md and LICENSE.");
        let b = part("second part", "Its summary.");
        let c = part("third part", "Another summary.");

        assert_eq!(
            message(&[&a], true),
            "chore: add base files\n\nREADME.md and LICENSE.\n"
        );
        assert_eq!(
            message(&[&a, &b, &c], true),
            "chore: add base files, second part and third part\n\n\
             README.md and LICENSE.\nIts summary.\nAnother summary.\n"
        );
    }

    #[test]
    fn without_a_body_the_message_is_only_the_subject() {
        let a = part("base files", "README.md and LICENSE.");
        let b = part("second part", "Its summary.");

        assert_eq!(message(&[&a], false), "chore: add base files\n");
        assert_eq!(
            message(&[&a, &b], false),
            "chore: add base files and second part\n"
        );
    }

    #[test]
    fn a_long_summary_is_wrapped_for_a_commit_body() {
        let long = part("x", &"word ".repeat(40));

        let text = message(&[&long], true);

        assert!(
            text.lines().all(|line| line.chars().count() <= 72),
            "{text}"
        );
    }
}
