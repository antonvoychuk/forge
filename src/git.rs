//! Starting the repository and committing to it.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::error::{Error, Failure};
use crate::requirements::Requirement;
use crate::system;

/// How much git a new project gets: none, a repository, or commits too.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    Nothing,
    Repository,
    Commit,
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

/// The files added, changed or deleted since the last commit, as git reports
/// them, and those an ignore file hides: forge wrote them all.
pub fn changes(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let status = git(
        dir,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignored",
        ],
    )?;
    parse_changes(&status)
}

/// The name commits in `dir` are made under: git's `user.name` there, or
/// `None` when it is unset or blank.
pub fn user_name(dir: &Path) -> Result<Option<String>, Error> {
    match git(dir, &["config", "--get", "user.name"]) {
        Ok(output) => {
            let name = String::from_utf8_lossy(&output).trim().to_string();
            Ok((!name.is_empty()).then_some(name))
        }
        // Exit 1: the key isn't set.
        Err(Error::Command {
            failure: Failure::Exited { status, .. },
            ..
        }) if status.code() == Some(1) => Ok(None),
        Err(other) => Err(other),
    }
}

/// Commits `files` under the identity and settings git is configured with.
pub fn commit(dir: &Path, message: &str, files: &[PathBuf]) -> Result<(), Error> {
    let mut add: Vec<&OsStr> = vec!["add".as_ref(), "--force".as_ref(), "--".as_ref()];
    add.extend(files.iter().map(|file| file.as_os_str()));
    git(dir, &add)?;
    git(dir, &["commit", "--message", message]).map(|_| ())
}

/// Reads `git status --porcelain=v1 -z`: records of `XY path`, separated by
/// NUL. A rename or copy is followed by the path it came from.
// shortcut: paths are raw bytes, which is unix only.
fn parse_changes(status: &[u8]) -> Result<Vec<PathBuf>, Error> {
    let mut records = status.split(|byte| *byte == 0);
    let mut files = Vec::new();
    while let Some(record) = records.next() {
        if record.is_empty() {
            continue;
        }
        let [x, y, b' ', path @ ..] = record else {
            return Err(Error::Command {
                command: "git status".to_string(),
                failure: Failure::Unreadable(format!(
                    "unexpected status record {:?}",
                    String::from_utf8_lossy(record)
                )),
            });
        };
        if [x, y].iter().any(|state| matches!(**state, b'R' | b'C')) {
            records.next();
        }
        files.push(PathBuf::from(OsString::from_vec(path.to_vec())));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_records_become_paths_and_a_rename_counts_once() {
        let status = b"?? new.txt\0 M src/main.rs\0R  after.rs\0before.rs\0 D gone.rs\0";

        let files = parse_changes(status).unwrap();

        let names: Vec<_> = files.iter().map(|file| file.to_str().unwrap()).collect();
        assert_eq!(names, ["new.txt", "src/main.rs", "after.rs", "gone.rs"]);
    }

    #[test]
    fn a_path_that_is_not_utf8_survives() {
        let files = parse_changes(b"?? caf\xe9.txt\0").unwrap();

        assert_eq!(files[0].as_os_str().as_encoded_bytes(), b"caf\xe9.txt");
    }

    #[test]
    fn output_that_is_not_status_records_is_an_error() {
        assert!(parse_changes(b"garbage\0").is_err());
    }
}
