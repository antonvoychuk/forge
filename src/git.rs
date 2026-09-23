//! Starting the repository.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::OnceLock;

use crate::error::Error;
use crate::requirements::Requirement;
use crate::system;

/// How much git a new project gets: none, or a repository.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    Nothing,
    Repository,
}

/// `git init --initial-branch` came with 2.28.
pub const FOR_REPOSITORY: Requirement = Requirement {
    program: "git",
    min: Some((2, 28)),
    needed_for: "to start the repository",
    skip: "--no-git",
};

/// Starts a repository in `dir` with its branch named `main`.
pub fn init(dir: &Path) -> Result<(), Error> {
    git(dir, &["init", "--initial-branch=main"]).map(|_| ())
}

/// Runs a git command without the variables that point git at a repository
/// (`GIT_DIR` and the like): an inherited one would send the command to some
/// other repository instead of the new project. The configuration variables
/// stay, since they carry the user's own settings.
fn git<S: AsRef<OsStr>>(dir: &Path, args: &[S]) -> Result<Vec<u8>, Error> {
    static LOCAL_ENV: OnceLock<Vec<String>> = OnceLock::new();
    let unset = match LOCAL_ENV.get() {
        Some(names) => names,
        None => {
            let names = system::capture(dir, "git", &["rev-parse", "--local-env-vars"])?;
            let names = String::from_utf8_lossy(&names);
            LOCAL_ENV.get_or_init(|| {
                names
                    .lines()
                    .filter(|name| !name.starts_with("GIT_CONFIG"))
                    .map(str::to_string)
                    .collect()
            })
        }
    };
    system::capture_without(dir, "git", args, unset)
}
