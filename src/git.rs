//! Starting the repository and committing to it.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::error::{Error, Failure};
use crate::requirements::Requirement;
use crate::system;

/// Where a new repository sends its commits.
pub struct Remote {
    pub url: String,
    /// Whether to push the commits once they are made.
    pub push: bool,
}

/// How much git a new project gets: none, a repository, or commits too.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    Nothing,
    Repository,
    /// A commit for each part of the project.
    Commit,
    /// One commit for everything.
    Single,
}

impl Setup {
    /// Whether the project's files are committed.
    pub fn commits(self) -> bool {
        matches!(self, Setup::Commit | Setup::Single)
    }
}

/// The name git gives the repository the commits are pushed to.
const ORIGIN: &str = "origin";

/// `git init --initial-branch` came with 2.28.
pub const FOR_REPOSITORY: Requirement = Requirement {
    program: "git",
    min: Some((2, 28)),
    needed_for: "to start the repository",
    skip: "--no-git",
    env: &[],
};

/// Starts a repository in `dir` with its branch named `main`.
pub fn init(dir: &Path) -> Result<(), Error> {
    git(dir, &["init", "--initial-branch=main"]).map(|_| ())
}

/// Whether `url` can be the repository's URL: some text with no whitespace or
/// control characters, and not starting like an option.
pub fn check_url(url: &str) -> Result<(), &'static str> {
    if url.is_empty() {
        Err("the URL can't be blank")
    } else if url.starts_with('-') {
        Err("the URL can't start with a dash")
    } else if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        Err("the URL can't hold whitespace or control characters")
    } else {
        Ok(())
    }
}

/// `url` as it is safe to show: without the user name and password in front of
/// the host, which can be a token, the way git leaves them out of its own
/// messages.
pub fn redact_url(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_string();
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    format!("{scheme}://{host}{tail}")
}

/// Adds `url` as the remote `origin`.
pub fn add_remote(dir: &Path, url: &str) -> Result<(), Error> {
    git(dir, &["remote", "add", ORIGIN, url]).map(|_| ())
}

/// Whether the repository in `dir` has a commit on `main`.
pub fn has_commits(dir: &Path) -> Result<bool, Error> {
    let args = ["for-each-ref", "--count=1", "refs/heads/main"];
    git(dir, &args).map(|listed| !listed.is_empty())
}

/// Pushes `main` to `origin` and makes it the branch's upstream. git never
/// asks for credentials in the terminal: the ones it can find are used, and a
/// push without them fails.
pub fn push(dir: &Path) -> Result<(), Error> {
    let args = ["push", "--set-upstream", ORIGIN, "main"];
    git_with(dir, &args, &[("GIT_TERMINAL_PROMPT", "0")]).map(|_| ())
}

/// Runs a git command.
fn git<S: AsRef<OsStr>>(dir: &Path, args: &[S]) -> Result<Vec<u8>, Error> {
    git_with(dir, args, &[])
}

/// Runs a git command with the variables in `set` added to its environment,
/// and without the variables that point git at a repository (`GIT_DIR` and the
/// like): an inherited one would send the command to some other repository
/// instead of the new project. The configuration variables stay, since they
/// carry the user's own settings.
fn git_with<S: AsRef<OsStr>>(
    dir: &Path,
    args: &[S],
    set: &[(&str, &str)],
) -> Result<Vec<u8>, Error> {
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
    system::capture_with(dir, "git", args, set, unset)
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
    fn a_url_is_text_that_git_will_not_read_as_an_option() {
        assert!(check_url("https://example.com/a/b.git").is_ok());
        assert!(check_url("git@example.com:a/b.git").is_ok());
        for bad in ["", "-x", "a b", "a\nb"] {
            assert!(check_url(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_url_is_shown_without_the_user_and_password_in_front_of_the_host() {
        for (url, shown) in [
            (
                "https://user:token@example.com/a/b.git",
                "https://example.com/a/b.git",
            ),
            (
                "https://token@example.com/a.git",
                "https://example.com/a.git",
            ),
            (
                "ssh://git@example.com:2222/a.git",
                "ssh://example.com:2222/a.git",
            ),
            ("https://example.com/a@b.git", "https://example.com/a@b.git"),
            ("https://u:p@example.com", "https://example.com"),
            ("git@example.com:a/b.git", "git@example.com:a/b.git"),
            ("/srv/a@b.git", "/srv/a@b.git"),
        ] {
            assert_eq!(redact_url(url), shown, "{url}");
        }
    }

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
